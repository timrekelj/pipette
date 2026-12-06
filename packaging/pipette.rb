cask "pipette" do
  version "0.1.0"
  sha256 "a4eeb43960dd885348c95183ca9a82894797b558323ac7ccfd93ad4e5e09d7b1"

  url "https://github.com/timrekelj/pipette/releases/download/v#{version}/Pipette.zip"
  name "Pipette"
  desc "Menu bar color picker"
  homepage "https://github.com/timrekelj/pipette"

  depends_on macos: ">= :ventura"

  app "Pipette.app"

  zap trash: "~/Library/Application Support/si.timrekelj.pipette"
end
