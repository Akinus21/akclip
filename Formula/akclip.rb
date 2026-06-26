class Akclip < Formula
  desc "Lightweight cross-platform command-line clipboard utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.41/akclip"
  version "0.0.41"
  sha256 "d12bb49ea16cffc59ff53765a7abadab5672a344d7c2a08820dd0963944438cb"
  license "MIT"

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
