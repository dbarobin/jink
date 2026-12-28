// Puts the installers of a release into the R2 bucket behind https://2040.ai/jink/download and
// deletes those of older versions.
//
//   npm run upload:r2 -- --dry-run     show what would happen, change nothing
//   npm run upload:r2                  take the installers from the GitHub release
//   --dir <folder>                     take them from a folder instead
//   --allow-downgrade                  also when the bucket has a newer version, which is then deleted
//
// The version is that of package.json. latest.json is written after every installer was checked in
// the bucket, and older versions go last. If anything fails before that, nothing is deleted and
// running it again continues. Files with other names are never touched.
//
// Settings, from the environment or from .env.r2 (not in Git):
//   R2_ACCOUNT_ID, R2_ACCESS_KEY_ID, R2_SECRET_ACCESS_KEY   token with "Object Read & Write"
//   R2_BUCKET     jink-downloads unless set
//   R2_ENDPOINT   only for buckets with a jurisdiction
import { createHash, createHmac } from "node:crypto";
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { readFile } from "node:fs/promises";
import http from "node:http";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const RELEASES = "https://github.com/dbarobin/jink/releases/download";
const SITE = "https://2040.ai/jink/download";
const LATEST = "latest.json";
const SUMS = "SHA256SUMS.txt";
/** The website's worker finds the files by these names. */
const SUFFIXES = ["_aarch64.dmg", "_x64.dmg", "_x64-setup.exe"];
const TYPES = { ".dmg": "application/x-apple-diskimage", ".exe": "application/vnd.microsoft.portable-executable" };

export const installers = (version) => SUFFIXES.map((s) => `Jink_${version}${s}`);
const versionOf = (key) => /^Jink_(\d+\.\d+\.\d+)_[^/]+$/.exec(key)?.[1];
const compare = (a, b) => {
  const [x, y] = [a, b].map((v) => v.split(".").map(Number));
  return x[0] - y[0] || x[1] - y[1] || x[2] - y[2];
};

// S3 API

const digest = (algorithm, data) => createHash(algorithm).update(data).digest("hex");
const hmac = (key, data) => createHmac("sha256", key).update(data).digest();
const encode = (s) => encodeURIComponent(s).replace(/[!'()*]/g, (c) => `%${c.charCodeAt(0).toString(16).toUpperCase()}`);
const queryString = (query) => Object.keys(query).sort().map((k) => `${encode(k)}=${encode(query[k])}`).join("&");

/** AWS Signature Version 4. `headers` have lowercase names and include host and x-amz-*. */
export function authorization({ method, pathname, query = {}, headers, accessKeyId, secretAccessKey, region = "auto" }) {
  const names = Object.keys(headers).sort();
  const canonical = [
    method, pathname, queryString(query), ...names.map((n) => `${n}:${String(headers[n]).trim()}`), "", names.join(";"), headers["x-amz-content-sha256"],
  ].join("\n");
  const time = headers["x-amz-date"];
  const scope = `${time.slice(0, 8)}/${region}/s3/aws4_request`;
  const key = scope.split("/").reduce(hmac, `AWS4${secretAccessKey}`);
  const signature = hmac(key, ["AWS4-HMAC-SHA256", time, scope, digest("sha256", canonical)].join("\n")).toString("hex");
  return `AWS4-HMAC-SHA256 Credential=${accessKeyId}/${scope},SignedHeaders=${names.join(";")},Signature=${signature}`;
}

export class Bucket {
  constructor({ endpoint, name, accessKeyId, secretAccessKey, retryMs = 1000 }) {
    Object.assign(this, { endpoint: new URL(endpoint), name, accessKeyId, secretAccessKey, retryMs });
  }

  async request(what, method, key, { query = {}, headers = {}, body } = {}) {
    const pathname = `/${encode(this.name)}${key ? `/${key.split("/").map(encode).join("/")}` : ""}`;
    const url = new URL(pathname, this.endpoint);
    url.search = queryString(query);
    for (let attempt = 1; ; attempt++) {
      const signed = {
        ...headers, host: url.host,
        "x-amz-content-sha256": digest("sha256", body ?? ""),
        "x-amz-date": new Date().toISOString().replace(/[-:]|\.\d+/g, ""),
      };
      const { host, ...sent } = signed;
      sent.authorization = authorization({ ...this, method, pathname, query, headers: signed });
      let problem;
      let retry = true;
      try {
        const response = await fetch(url, { method, headers: sent, body, signal: AbortSignal.timeout(180_000) });
        const text = await response.text();
        if (response.ok) return text;
        const code = /<Code>([^<]*)<\/Code>/.exec(text)?.[1];
        problem = `HTTP ${response.status}${code ? ` ${code}` : ""}.`;
        if (response.status === 403) problem += " Check the access key, and that its token may read and write this bucket.";
        if (code === "NoSuchBucket") problem += " Check R2_BUCKET and R2_ACCOUNT_ID.";
        retry = response.status === 408 || response.status === 429 || response.status >= 500;
      } catch (error) {
        problem = error.cause?.message || error.message;
        if (/handshake failure/i.test(problem)) problem += ". Check R2_ACCOUNT_ID.";
      }
      if (!retry || attempt === 4) throw new Error(`${what}: ${problem}`);
      console.warn(`  ${what}: ${problem} Trying again (${attempt} of 3)`);
      await sleep(this.retryMs * 3 ** (attempt - 1));
    }
  }

  /** Key → { size, etag } of everything in the bucket. */
  async list() {
    const entities = { lt: "<", gt: ">", quot: '"', apos: "'", "#39": "'", amp: "&" };
    const field = (xml, name) =>
      (new RegExp(`<${name}>([^<]*)</${name}>`).exec(xml)?.[1] ?? "").replace(/&(lt|gt|quot|apos|#39|amp);/g, (_, e) => entities[e]);
    const objects = new Map();
    for (let token; ; ) {
      const query = { "list-type": "2", ...(token && { "continuation-token": token }) };
      const text = await this.request("Reading the bucket", "GET", "", { query });
      if (!/<ListBucketResult[\s>]/.test(text)) throw new Error("Reading the bucket: the answer is not a list of files. Check R2_ENDPOINT.");
      for (const [, xml] of text.matchAll(/<Contents>([\s\S]*?)<\/Contents>/g)) {
        objects.set(field(xml, "Key"), { size: Number(field(xml, "Size")), etag: field(xml, "ETag").replaceAll('"', "") });
      }
      if (field(text, "IsTruncated") !== "true") return objects;
      token = field(text, "NextContinuationToken");
      if (!token) throw new Error("Reading the bucket: the list is not complete.");
    }
  }

  put(key, body, headers) {
    return this.request(`Uploading ${key}`, "PUT", key, { body, headers });
  }

  delete(key) {
    return this.request(`Deleting ${key}`, "DELETE", key);
  }
}

// Installers

/** Reads one file of the release; `null` when it does not exist. */
export const fromFolder = (dir) => (name) =>
  readFile(path.join(dir, name)).catch((error) => {
    if (error.code === "ENOENT") return null;
    throw error;
  });

const fromGitHub = (version) => async (name) => {
  const response = await fetch(`${RELEASES}/v${version}/${name}`, { signal: AbortSignal.timeout(180_000) });
  if (response.status === 404) return null;
  if (!response.ok) throw new Error(`Downloading ${name}: HTTP ${response.status}`);
  return Buffer.from(await response.arrayBuffer());
};

/** A file that was only half written must not reach anybody. */
const complete = (name, data) =>
  name.endsWith(".dmg") ? data.length > 512 && data.toString("latin1", data.length - 512, data.length - 508) === "koly" : data.toString("latin1", 0, 2) === "MZ";

export async function load(read, version) {
  const names = installers(version);
  const [sums, ...found] = await Promise.all([SUMS, ...names].map(read));
  const missing = names.filter((_, i) => !found[i]);
  if (missing.length) throw new Error(`These installers of version ${version} are missing: ${missing.join(", ")}`);
  const expected = new Map(sums?.toString().split("\n").map((line) => line.trim().split(/\s+\*?/).reverse()));
  return names.map((name, i) => {
    const data = found[i];
    if (!complete(name, data)) throw new Error(`${name} is not a complete installer.`);
    if (sums && expected.get(name) !== digest("sha256", data)) throw new Error(`${name} does not match ${SUMS}.`);
    return { name, data, md5: digest("md5", data) };
  });
}

export async function upload({ bucket, version, files, dryRun = false, allowDowngrade = false, log = console.log }) {
  const before = await bucket.list();
  const stored = [...before.keys()];
  const newer = stored.filter((k) => versionOf(k) && compare(versionOf(k), version) > 0);
  if (newer.length && !allowDowngrade) {
    throw new Error(`The bucket has a newer version than ${version}: ${newer.join(", ")}. Use --allow-downgrade to replace it.`);
  }
  // The ETag of an R2 object is its MD5.
  const same = (objects, f) => objects.get(f.name)?.size === f.data.length && objects.get(f.name).etag === f.md5;

  log(`Jink ${version} → ${bucket.name}${dryRun ? " (dry run, nothing is changed)" : ""}`);
  for (const f of files) {
    if (same(before, f)) {
      log(`  unchanged  ${f.name}`);
      continue;
    }
    log(`  upload     ${f.name} (${(f.data.length / 1e6).toFixed(1)} MB)`);
    if (dryRun) continue;
    await bucket.put(f.name, f.data, {
      "content-type": TYPES[path.extname(f.name)],
      "content-disposition": `attachment; filename="${f.name}"`,
      // Short, because a build may be repeated under the same version.
      "cache-control": "public, max-age=300",
    });
  }
  if (!dryRun) {
    const after = await bucket.list();
    const wrong = files.filter((f) => !same(after, f)).map((f) => f.name);
    if (wrong.length) throw new Error(`These files did not arrive intact, so nothing was deleted: ${wrong.join(", ")}. Run the script again.`);
    await bucket.put(LATEST, `${JSON.stringify({ version })}\n`, { "content-type": "application/json", "cache-control": "no-cache" });
  }
  for (const key of stored.filter((k) => versionOf(k) && versionOf(k) !== version)) {
    log(`  delete     ${key}`);
    if (!dryRun) await bucket.delete(key);
  }
}

/** The upload is done by now, so a problem here is only a warning. */
async function checkSite(version) {
  try {
    const response = await fetch(`${SITE}/mac-arm`, { method: "HEAD", redirect: "manual", signal: AbortSignal.timeout(20_000) });
    const location = response.headers.get("location") ?? "";
    if (location.endsWith(`/jink/download/Jink_${version}_aarch64.dmg`)) return console.log(`Done: ${SITE}/mac-arm now gives version ${version}.`);
    console.warn(`warning: uploaded, but ${SITE}/mac-arm answers ${response.status} ${location}. Is the website deployed?`);
  } catch (error) {
    console.warn(`warning: uploaded, but ${SITE} could not be checked: ${error.cause?.message || error.message}`);
  }
}

async function main() {
  const { values } = parseArgs({
    options: { dir: { type: "string" }, "dry-run": { type: "boolean" }, "allow-downgrade": { type: "boolean" } },
  });
  const settings = path.join(ROOT, ".env.r2");
  if (existsSync(settings)) process.loadEnvFile(settings); // the environment wins
  // Uses HTTPS_PROXY like other tools, where Node.js can.
  if (process.env.HTTPS_PROXY || process.env.https_proxy) http.setGlobalProxyFromEnv?.();

  const env = (name) => process.env[name]?.trim();
  const endpoint = env("R2_ENDPOINT") || (env("R2_ACCOUNT_ID") && `https://${env("R2_ACCOUNT_ID")}.r2.cloudflarestorage.com`);
  const missing = ["R2_ACCESS_KEY_ID", "R2_SECRET_ACCESS_KEY"].filter((k) => !env(k));
  if (!endpoint) missing.unshift("R2_ACCOUNT_ID");
  if (missing.length) throw new Error(`Missing settings: ${missing.join(", ")}. Copy .env.r2.example to .env.r2 and fill it in.`);

  const { version } = JSON.parse(readFileSync(path.join(ROOT, "package.json"), "utf8"));
  const files = await load(values.dir ? fromFolder(values.dir) : fromGitHub(version), version);
  await upload({
    bucket: new Bucket({
      endpoint, name: env("R2_BUCKET") || "jink-downloads",
      accessKeyId: env("R2_ACCESS_KEY_ID"), secretAccessKey: env("R2_SECRET_ACCESS_KEY"),
    }),
    version, files, dryRun: values["dry-run"], allowDowngrade: values["allow-downgrade"],
  });
  if (!values["dry-run"]) await checkSite(version);
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((error) => {
    console.error(`error: ${error.message}`);
    process.exitCode = 1;
  });
}
