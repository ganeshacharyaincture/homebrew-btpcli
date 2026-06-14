class Btpcli < Formula
  desc "SAP BTP Cloud Foundry management CLI"
  homepage "https://github.com/ganeshacharyaincture/btpcli"
  url "https://github.com/ganeshacharyaincture/btpcli/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "66f157ee6d57802c45046f70294c5ad25c47f63d90abfa59a1798fa5d4ea21c9"
  license "MIT"

  bottle do
    root_url "https://github.com/ganeshacharyaincture/btpcli/releases/download/v0.1.0"
    sha256 cellar: :any_skip_relocation, arm64_sonoma: "c0f0c1057fdd4c5e28b529bd149e54778e38dae9727dac82c8e3b39c4919986e"
    sha256 cellar: :any_skip_relocation, x86_64_linux:  "6c500b9ab8961e23282aa2025a0956da10d491e525cec0b4cfb4f8c8c7970b57"
  end

  depends_on "rust" => :build

  def install
    system "cargo", "install", "--root", prefix, "--path", "."
  end

  test do
    assert_match "btpcli", shell_output("#{bin}/btpcli --help")
  end
end
