class Btpcli < Formula
  desc "SAP BTP Cloud Foundry management CLI"
  homepage "https://github.com/ganeshacharyaincture/btpcli"
  url "https://github.com/ganeshacharyaincture/btpcli/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "4f526b64a5f79817e9a2c71b8c83f82130b175fa3511ebaa19823e7996964816"
  license "MIT"

  bottle do
    root_url "https://github.com/ganeshacharyaincture/btpcli/releases/download/v0.1.0"
    sha256 cellar: :any_skip_relocation, arm64_sonoma: "c0f0c1057fdd4c5e28b529bd149e54778e38dae9727dac82c8e3b39c4919986e"
  end

  depends_on "rust" => :build

  def install
    system "cargo", "install", "--root", prefix, "--path", "."
  end

  test do
    assert_match "btpcli", shell_output("#{bin}/btpcli --help")
  end
end
