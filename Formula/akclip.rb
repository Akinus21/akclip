class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.85/akclip"
  version "0.0.85"
  sha256 "949693b6746ef175a22eaa18e6491b23c02bcfe053a56d8d0e4f8b702dc629e1"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.85"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "6667389600ec195c55fc51c37c3d7e090a8c102aa23b98c9e66121f60fd4ea0a"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "c86c356360ca6f45eeadb19b354075701af5fd32462b583165e664ac9428b2cc"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
