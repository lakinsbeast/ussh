class Ussh < Formula
  desc "Remote shell for AI coding agents — survives roam, keeps kitty graphics/keyboard"
  homepage "https://github.com/lakinsbeast/ussh"
  version "0.1.3"
  license "MIT"

  on_macos do
    url "https://github.com/lakinsbeast/ussh/releases/download/v#{version}/ussh-macos-brew.tar.gz"
    sha256 "bab563df348bad7cb9d0c9f00ecfc98a16e4a0dd067c1c176575e5a4fb414563"
  end

  on_linux do
    on_intel do
      url "https://github.com/lakinsbeast/ussh/releases/download/v#{version}/ussh-linux-x86_64-brew.tar.gz"
      sha256 "42a8d3a22b13c1aa976e2c769582104a332a35a45f148c26beda99621ef652a6"
    end
    on_arm do
      url "https://github.com/lakinsbeast/ussh/releases/download/v#{version}/ussh-linux-aarch64-brew.tar.gz"
      sha256 "d2c8d9f2c9db267582e082778b0bbebc2fe97be5276fcd0c7d0228feb5bc4d54"
    end
  end

  def install
    bin.install "ussh"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/ussh -V")
  end
end
