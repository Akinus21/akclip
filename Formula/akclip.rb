class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.66/akclip"
  version "0.0.66"
  sha256 "c347b808beb0a854f780d949cd00790f9374619b93190e7a492c1d7be959aec4"
  license "MIT"

  bottle do
    rebuild 1
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.66"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "44c538605abf2b988b2dfdc0cc5b6a3bed3a095922ea8a4feec2ebc0eab0ace7"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "20a6d701bf728e3db24c26bffe09c817d8fe1b56ef12c7891e7f2798eff1e53d"
  end

  def install
    bin.install "akclip"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
