cask "jink" do
  arch arm: "aarch64", intel: "x64"

  # Filled in by scripts/update-cask.sh once a release is published.
  version "0.2.0"
  sha256 arm:   "b6519ce3cd5883ae8e6bacd842c948758b02a74e0cb1f1d486006eb2f95515f0",
         intel: "baa494ebed85391e48b509a6ae08fb9a65664f5c25537bc88ccb0321c8df4606"

  url "https://github.com/dbarobin/jink/releases/download/v#{version}/Jink_#{version}_#{arch}.dmg"
  name "Jink"
  desc "Sends every link to the right browser"
  homepage "https://github.com/dbarobin/jink"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on macos: :monterey

  app "Jink.app"

  uninstall launchctl: "Jink",
            quit:      "io.github.dbarobin.jink"

  zap trash: [
    "~/Library/Application Support/io.github.dbarobin.jink",
    "~/Library/Caches/io.github.dbarobin.jink",
    "~/Library/LaunchAgents/Jink.plist",
    "~/Library/WebKit/io.github.dbarobin.jink",
  ]

  caveats <<~EOS
    Jink is not notarized by Apple. If macOS blocks the first launch, open
    System Settings > Privacy & Security and choose "Open Anyway".
  EOS
end
