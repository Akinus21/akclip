class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.65/akclip"
  version "0.0.65"
  sha256 "ab8261e8338ae7c91df11cb03519e293e783d7d2c24add0066fa543f2c886f84"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.65"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "255d52491dc5477c209ed789b7b37f10b934ba9196ce4b28b1a477f2f476b68a"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "7a950a3b5deb6bd51e884a9bc0132956c1162e164b9b5d2a32c765c3b6b91816"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
