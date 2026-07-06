class Akclip < Formula
  desc "Command-line clipboard utility with OSC52 support"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.1.0/akclip-v0.1.0"
  version "0.1.0"
  sha256 "9bdbeeca94f005fe25b1525bb7cdb9c671cfed75ca5b5e07ff4fc79fbe9c37d1"
  license "MIT"

  bottle do
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.1.0"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "8ccee73c733c06f58f32b1f698e6bb6952f2e0269d27267ac9849a18778411eb"
    sha256 cellar: :any_skip_relocation, arm64_linux: "88c0468f3d5c3c2aaee9721e5b99c4a5bdc8051cbad306b3eb83a17bf08f4426"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
