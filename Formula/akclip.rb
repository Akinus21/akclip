class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.67/akclip"
  version "0.0.67"
  sha256 "d734f47183cffc3c778b31fc08dff6bd25d26b83f17e956cdd0277e5269d3bc2"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.67"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "d06b2081d3074bf9337d693e5f0b182121940e6a66edf26d546dfc12f14a4a18"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "44fb1e8072544ab2f692fd7f191b31b7ed94814d26883c10698540020aeb502a"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
