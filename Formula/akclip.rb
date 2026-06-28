class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.87/akclip"
  version "0.0.87"
  sha256 "cc4f57b6416399ee5ac255c5160e04e1fea1fe5ad5ab628774e57bd0e553306a"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.87"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "9a88dcaec269cc81f4c4d94d148feb1ddafe3069672dbf33c3e0812e6ad4dd6c"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "92ef87f6a0ac8d962114a5570379c56858e86f92a4214971b19c82f64eef165b"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
