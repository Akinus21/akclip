class Akclip < Formula
  desc "Command-line clipboard utility with OSC52 support"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.1.1/akclip-v0.1.1"
  version "0.1.1"
  sha256 "3d7132a4e0264e0b65ed25af41b9d7a1b0d7ad2099af68119b9ad93cad93a26f"
  license "MIT"

  bottle do
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.1.1"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "ee4c40d6ae9309d3be8925f3258372c56aa205d93124088f496d6c8398f220cc"
    sha256 cellar: :any_skip_relocation, arm64_linux: "1fc12ff932eaf2310152165b00a338b1ecb756d2db365dfc73a2c0c5d9bd07cc"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
