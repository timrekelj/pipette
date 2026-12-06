cask "pipette" do
  version "0.1.0"
  sha256 "0000000000000000000000000000000000000000000000000000000000000000"

  url "https://github.com/timrekelj/pipette/releases/download/v#{version}/Pipette.zip"
  name "Pipette"
  desc "Menu bar color picker"
  homepage "https://github.com/timrekelj/pipette"

  depends_on macos: ">= :ventura"

  app "Pipette.app"

  zap trash: "~/Library/Application Support/si.timrekelj.pipette"
end
