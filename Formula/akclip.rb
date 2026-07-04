class Akclip < Formula
  desc "Command-line clipboard utility with OSC52 support"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.93/akclip"
  version "0.0.93"
  sha256 "67d22bcda479580f3b69d5d4f239529dc64e098fcf5beb8bd54851b883641ef4"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.93"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "67d22bcda479580f3b69d5d4f239529dc64e098fcf5beb8bd54851b883641ef4"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
