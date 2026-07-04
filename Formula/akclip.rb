class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.92/akclip"
  version "0.0.92"
  sha256 "1296203a3e4d94ea5fd0175bab58da1a3c545650ef3ef19d02d7ae5d8ce78751"
  license "MIT"

  bottle do
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.92"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "c9c8eee91c57614aff25b15a607819c077ef36f3f027bf96302a0114d2b0ef7a"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
