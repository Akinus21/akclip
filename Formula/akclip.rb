class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.64/akclip"
  version "0.0.64"
  sha256 "062347284df10ef5e784d9bb63df6254b9e9d84ab88d330f4bfff6344aadde2c"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.64"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "7fc9a2e8b8b44789f61005b42cd41589ebf69172b32c7b8a2f879bdde9f88d3f"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "70988ff34121cb0d2db03c6a484045c5b3d2041997f840865c3c537e757bacba"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
