class Ussh < Formula
  desc "Remote shell for AI coding agents — survives roam, keeps kitty graphics/keyboard"
  homepage "https://github.com/lakinsbeast/ussh"
  version "0.1.0"
  license "MIT"

  on_macos do
    url "https://github.com/lakinsbeast/ussh/releases/download/v#{version}/ussh-macos-brew.tar.gz"
    sha256 "f2dc6ef4d23721e986be5faf9274ad70412647d5d7dba5759a935608e8ee9c24"
  end

  on_linux do
    on_intel do
      url "https://github.com/lakinsbeast/ussh/releases/download/v#{version}/ussh-linux-x86_64-brew.tar.gz"
      sha256 "7584d556113e74062a3a86f82cf3cd4786cc56036b8a0b38e7af86376ae3a702"
    end
    on_arm do
      url "https://github.com/lakinsbeast/ussh/releases/download/v#{version}/ussh-linux-aarch64-brew.tar.gz"
      sha256 "f76308e01e1212769e7f6b511cf8c88ac063be1d69c5233f81bc74a0e7446015"
    end
  end

  def install
    bin.install "ussh"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/ussh -V")
  end
end
