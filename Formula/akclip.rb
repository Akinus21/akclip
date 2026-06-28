class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.90/akclip"
  version "0.0.90"
  sha256 "ed06374b03936e11d4a020a1a29cc4d3fa5cca5c850cbb7472b6c6be0efe7765"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.90"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "1b913ee7b2931273782a947e4086a908e2641704da2b3d92be0e4727972480cd"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "018ddd3b585a4f15d99702336c9bce105d8bb5a684ee6ae57d29620d0dea88c0"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
