cask "pipette" do
  version "0.1.1"
  sha256 "ffcb58b69b9df695d4a71cfc3ae6779d55f3f9fa7c62c981335ad9de1bf0c579"

  url "https://github.com/timrekelj/pipette/releases/download/v#{version}/Pipette.zip"
  name "Pipette"
  desc "Menu bar color picker"
  homepage "https://github.com/timrekelj/pipette"

  depends_on macos: ">= :ventura"

  app "Pipette.app"

  zap trash: "~/Library/Application Support/si.timrekelj.pipette"
end
