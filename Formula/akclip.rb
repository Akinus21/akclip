class Akclip < Formula
  desc "A lightweight cross-platform clipboard utility"
  homepage "https://github.com/Akinus21/akclip"
  url "https://github.com/Akinus21/akclip/releases/download/0.0.32/akclip"
  version "0.0.32"
  license "MIT"
  bottle :unneeded

  def install
    bin.install "akclip"
  end

  test do
    system "#{bin}/akclip", "--version"
  end
end
