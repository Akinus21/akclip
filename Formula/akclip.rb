class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.81/akclip"
  version "0.0.81"
  sha256 "0f5e739b91bbe7d93b66b290b9d0d7487f5072bf275581544e1901ca40e68edb"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.81"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "cc2aa9a2d9480c6f5c96883c4bd41f0a08a5cdde7e7115d9097959b92af30afd"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "c2452848bb322bfba87f142c4ca7795383522abba935c1883d8e10f44081d7d6"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
