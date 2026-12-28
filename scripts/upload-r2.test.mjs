import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import http from "node:http";
import { test } from "node:test";
import { authorization, Bucket, installers, load, upload } from "./upload-r2.mjs";

const hash = (algorithm, data) => createHash(algorithm).update(data).digest("hex");
const quiet = { log: () => {} };

/** A release in memory: name → contents. */
function release(version) {
  const files = new Map(
    installers(version).map((name) => [
      name,
      name.endsWith(".dmg") ? Buffer.concat([Buffer.from(name), Buffer.from("koly"), Buffer.alloc(508)]) : Buffer.from(`MZ${name}`),
    ]),
  );
  files.set("SHA256SUMS.txt", Buffer.from([...files].map(([name, data]) => `${hash("sha256", data)}  ${name}\n`).join("")));
  return files;
}
const read = (files) => async (name) => files.get(name) ?? null;

/** A bucket in memory that lists two files per page. `fail` may give a status. */
async function r2(t, keys = [], fail = () => 0) {
  const objects = new Map(keys.map((k) => [k, { body: Buffer.from("old"), headers: {} }]));
  const calls = [];
  const server = http.createServer(async (req, res) => {
    const body = Buffer.concat(await req.toArray());
    const url = new URL(req.url, "http://x");
    const key = decodeURIComponent(url.pathname.replace(/^\/bucket\/?/, ""));
    calls.push(`${req.method} ${key}`);
    const status = fail(req.method, key);
    if (status) return res.writeHead(status).end("<Error><Code>Broken</Code></Error>");
    assert.match(req.headers.authorization, /^AWS4-HMAC-SHA256 Credential=id\/\d{8}\/auto\/s3\/aws4_request,/);
    assert.equal(hash("sha256", body), req.headers["x-amz-content-sha256"]);
    if (req.method === "PUT") objects.set(key, { body, headers: req.headers });
    if (req.method === "DELETE") objects.delete(key);
    if (req.method !== "GET") return res.writeHead(req.method === "DELETE" ? 204 : 200).end();
    const all = [...objects.keys()].sort();
    const from = Number(url.searchParams.get("continuation-token") ?? 0);
    const more = from + 2 < all.length;
    const contents = all.slice(from, from + 2).map((k) => {
      const { body } = objects.get(k);
      return `<Contents><Key>${k.replaceAll("&", "&amp;")}</Key><Size>${body.length}</Size><ETag>&quot;${hash("md5", body)}&quot;</ETag></Contents>`;
    });
    res.end(`<ListBucketResult><IsTruncated>${more}</IsTruncated><NextContinuationToken>${from + 2}</NextContinuationToken>${contents.join("")}</ListBucketResult>`);
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  t.after(() => server.close());
  t.mock.method(console, "warn", () => {});
  const bucket = new Bucket({ endpoint: `http://127.0.0.1:${server.address().port}`, name: "bucket", accessKeyId: "id", secretAccessKey: "secret", retryMs: 1 });
  return { bucket, objects, keys: () => [...objects.keys()].sort(), changes: () => calls.filter((c) => !c.startsWith("GET")) };
}

test("signs requests like Amazon's own examples", () => {
  const base = { method: "GET", accessKeyId: "AKIAIOSFODNN7EXAMPLE", secretAccessKey: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY", region: "us-east-1" };
  const headers = {
    host: "examplebucket.s3.amazonaws.com", "x-amz-date": "20130524T000000Z",
    "x-amz-content-sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
  };
  assert.match(authorization({ ...base, pathname: "/test.txt", headers: { ...headers, range: "bytes=0-9" } }), /Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41$/);
  assert.match(authorization({ ...base, pathname: "/", query: { prefix: "J", "max-keys": "2" }, headers }), /Signature=34b48302e7b5fa45bde8084f4b7868a86f0a534bc59db6670ed5711ef69dc6f7$/);
});

test("uploads, points latest.json at the version, then deletes older versions and nothing else", async (t) => {
  const s = await r2(t, [...installers("0.9.0"), "a & b.txt", "Jink_notes.txt", "latest.json"]);
  const files = await load(read(release("0.10.0")), "0.10.0");
  await upload({ bucket: s.bucket, version: "0.10.0", files, ...quiet });
  assert.deepEqual(s.keys(), [...installers("0.10.0"), "a & b.txt", "Jink_notes.txt", "latest.json"].sort());
  assert.deepEqual(JSON.parse(s.objects.get("latest.json").body), { version: "0.10.0" });
  assert.match(s.objects.get("Jink_0.10.0_aarch64.dmg").headers["content-disposition"], /^attachment/);
  const changes = s.changes();
  assert.equal(changes[3], "PUT latest.json");
  assert.ok(changes.slice(4).every((c) => c.startsWith("DELETE Jink_0.9.0")));

  // Again, with one file built anew.
  files[2] = { ...files[2], data: Buffer.from("MZ new"), md5: hash("md5", "MZ new") };
  await upload({ bucket: s.bucket, version: "0.10.0", files, ...quiet });
  assert.deepEqual(s.changes().slice(changes.length), ["PUT Jink_0.10.0_x64-setup.exe", "PUT latest.json"]);
});

test("repeats after a short problem and deletes nothing when an upload fails", async (t) => {
  const files = await load(read(release("0.2.0")), "0.2.0");
  let left = 2;
  const shaky = await r2(t, installers("0.1.0"), (method, key) => (method === "PUT" && key.endsWith(".exe") && left-- > 0 ? 503 : 0));
  await upload({ bucket: shaky.bucket, version: "0.2.0", files, ...quiet });
  assert.deepEqual(shaky.keys(), [...installers("0.2.0"), "latest.json"].sort());

  for (const [status, attempts] of [[500, 4], [403, 1]]) {
    const s = await r2(t, installers("0.1.0"), (method, key) => (method === "PUT" && key.endsWith(".exe") ? status : 0));
    await assert.rejects(upload({ bucket: s.bucket, version: "0.2.0", files, ...quiet }), new RegExp(`exe: HTTP ${status}`));
    assert.equal(s.changes().filter((c) => c.endsWith(".exe")).length, attempts);
    assert.ok(!s.changes().some((c) => c.startsWith("DELETE") || c === "PUT latest.json"));
  }
});

test("refuses incomplete releases and downgrades", async (t) => {
  const change = (name, data) => {
    const files = release("0.2.0");
    data ? files.set(name, Buffer.from(data)) : files.delete(name);
    return load(read(files), "0.2.0");
  };
  await assert.rejects(change("Jink_0.2.0_x64.dmg"), /missing: Jink_0\.2\.0_x64\.dmg/);
  await assert.rejects(change("Jink_0.2.0_x64.dmg", "half a file"), /not a complete/);
  await assert.rejects(change("Jink_0.2.0_x64-setup.exe", "MZ other"), /does not match SHA256SUMS/);
  assert.equal((await change("SHA256SUMS.txt")).length, 3);

  const files = await change("other.txt");
  const s = await r2(t, installers("0.10.0"));
  const run = (more) => upload({ bucket: s.bucket, version: "0.2.0", files, ...quiet, ...more });
  await assert.rejects(run(), /newer version/);
  await run({ allowDowngrade: true, dryRun: true });
  assert.deepEqual(s.changes(), []);
  await run({ allowDowngrade: true });
  assert.deepEqual(s.keys(), [...installers("0.2.0"), "latest.json"].sort());
});
