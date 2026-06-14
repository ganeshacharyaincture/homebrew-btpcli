class Btpcli < Formula
  desc "SAP BTP Cloud Foundry management CLI"
  homepage "https://github.com/ganeshacharyaincture/btpcli"
  url "https://github.com/ganeshacharyaincture/btpcli/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "REPLACE_WITH_SOURCE_TARBALL_SHA256"
  license "MIT"

  bottle do
    root_url "https://github.com/ganeshacharyaincture/btpcli/releases/download/v0.1.0"
    sha256 arm64_sonoma: "REPLACE_WITH_ARM64_SHA256"
    sha256 arm64_ventura: "REPLACE_WITH_ARM64_SHA256"
  end

  depends_on "rust" => :build

  def install
    system "cargo", "install", "--root", prefix, "--path", "."
  end

  test do
    assert_match "btpcli", shell_output("#{bin}/btpcli --help")
  end
end
