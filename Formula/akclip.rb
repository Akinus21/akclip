class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.83/akclip"
  version "0.0.83"
  sha256 "fdfab78ea0b61e3dc370631e0a30c85d750fcccf72dc6b55b7462b8a5543d2b7"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.83"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "41521b0b6dc5ad29b9b90befbfb62612dd1055c46cdb597f6335dd70eaf8e12b"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "e04bb20ff868bd1e6bd6160469da35f5236cf8f7e8696861517aa558984aabd6"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
