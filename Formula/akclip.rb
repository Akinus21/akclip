class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.71/akclip"
  version "0.0.71"
  sha256 "3a3e26ee3e5bf5c77bc3f8d511b403f8f256aaf8a926420ff7a488908f9c4615"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.71"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "b4fd6634ed6a77f0f3d393cfcc68cfaea7dfad6d9e9bfd2efc564ab4d79734ef"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "9a9cb740237bdac5f9238caa5ee1322b082921134ce3cedc0782d5727d4e12e1"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
