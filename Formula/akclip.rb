class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.70/akclip"
  version "0.0.70"
  sha256 "4fe28da082ded3f34b700a9bfafb4d57db10a2f84ffe9e2f4006623fba57f244"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.70"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "02db863eb79d638b240acbb39e600740431ee3357b7013a1ee0a8b0e17173a56"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "fb2004ece0ee24e89a372db6911615a87829ae3d570bbd56ab903971ab700e7d"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
