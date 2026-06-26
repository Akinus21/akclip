class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.68/akclip"
  version "0.0.68"
  sha256 "9929db116f3d3d06467e0f27dd1d866ef354f8d43c2cae9990580a4ffe7845e9"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.68"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "f113cdd81709075a49dc4346c7ea826e1b26e27716f48eeb4b08df8e04d05872"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "0afd6f29029031894aa508900e0414fdb4346bb13e951b9e72c092d737793301"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
