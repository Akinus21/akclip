class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.84/akclip"
  version "0.0.84"
  sha256 "a0dc833b8d03e5f916a6e5f5d5a309adbe5753e02ff9aaac67e43d2c8d329aa8"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.84"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "8268bd34b679a97d1cb3e42d28320858c861a5e746a6256e18f7509a07c40f31"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "a76205cd71d187e32093a242a73fffd3cb11f8a3f4bd9fc10e91b9cd5907f588"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
