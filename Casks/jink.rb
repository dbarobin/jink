cask "jink" do
  arch arm: "aarch64", intel: "x64"

  # Filled in by scripts/update-cask.sh once a release is published.
  version "0.1.0"
  sha256 arm:   "f070c6b531226a0d29daa6806fa7b411d12b315324cae8e30b3e559a5bc47c22",
         intel: "f02141ebb0cf0fea3f198e130e69e31877732d0ca08f5f2e9d750226b7fe7481"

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
