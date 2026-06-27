class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.69/akclip"
  version "0.0.69"
  sha256 "8d0fc2f7234bff5f9cd5f2aa99264cfc9dbbcf797a8581cd70c4467fd4fd0f53"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.69"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "2a34b1064e2ce94e0e7b06cb07359eb7dcb54460e7dd1a37cd43251c90e23718"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "32bf7ce0cb7052612463b594ce79ddf7525e3f1e7efc19644d1872ba8827eee3"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
