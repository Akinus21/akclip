class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.82/akclip"
  version "0.0.82"
  sha256 "f5c8c02f93e5edfffd3be894806973c2950d10447d28eb17bc21b5ba7ebca4ba"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.82"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "7613bb7745cb6a0253a06302377b24e450dc05c6c9d07ea9e73b7d84e0105830"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "073e07dee5e3557a75a794b691ef3fc285836b160fd890266f894b96c45c4ec2"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
