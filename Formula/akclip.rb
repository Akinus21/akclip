class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.89/akclip"
  version "0.0.89"
  sha256 "8fb0d7b5f7d61169e9614a49b6b015381a4b7b69ca5312b30edd50b629679927"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.89"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "07bd8ee899d6b08f1e98084b1b3300c806c1ec16e44d78135abb7953c432ba70"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "0fd6600ff3ed9a776d8bcdb286581e824c8d170844e6de8f2fe8e9434c44be90"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
