class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.74/akclip"
  version "0.0.74"
  sha256 "ccc04176f05dac0edbb71e41bcc656a2ea07f8573e92403bcf55ad8cdfcb05df"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.74"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "cbec92ca7e763964d3089e5d9a47e0eb32b0fe16ac09c09e469a33dc969cc9ad"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "e0d942b4028cd088287ec64c0d73f04424303b9acfadc239ccaa1bfb4d85acd4"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
