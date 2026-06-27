class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.73/akclip"
  version "0.0.73"
  sha256 "0a33d8485b74f2c314f55f2af5dbf1829c88e36ead46fb19695d26dc5cb29a49"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.73"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "0b428ced16dfb9009cecb0f138d0c4636a4a18a12ea0ff090dab46dac8e73b2e"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "d38488a3a2b0370f4c9a12ed15f961da3443cc7391fd29949a8b604cd4bf4755"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
