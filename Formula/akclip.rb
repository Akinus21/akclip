class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.86/akclip"
  version "0.0.86"
  sha256 "48434fee2333a7d96d4b9e85fd55f1ad810082ed060b4651ef02e142dcc0744e"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.86"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "5bad33f82fec7400ea321a6d4a81f91404042852512318b8acb7bb4638b19366"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "01bb5a578136411e73cc2073cca2c4aa04de59dbb762fa40b68374507eca1fc9"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
