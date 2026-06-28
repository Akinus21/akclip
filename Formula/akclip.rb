class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.88/akclip"
  version "0.0.88"
  sha256 "286a9e525f6a6bdb83ebb8adb84c31306110d21a91a87d7be27c44c660ddb041"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.88"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "0b37d4a202215b3f2b9ffeb15f3c1aeb207dd3f38f8384d6eb8c2aa86cbcf93b"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "e5bced3ed27f2abf6ce65019e52d4ae8f4f6aceed08ed5d4ca2f02cde420abc7"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
