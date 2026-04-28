# Homebrew formula for paperprism.
# Drop into a tap repo (e.g. chrisolson/homebrew-paperprism/Formula/paperprism.rb).
# After cutting a release, run `scripts/update-homebrew-shas.sh <version>` to refresh URLs+sha256s.

class Paperprism < Formula
  desc "Multi-agent academic figure generator (Rust port of PaperBanana)"
  homepage "https://github.com/chrisolson/paperprism"
  version "0.1.0"
  license "Apache 2.0"

  on_macos do
    on_arm do
      url "https://github.com/chrisolson/paperprism/releases/download/v#{version}/paperprism-aarch64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_AARCH64_DARWIN_SHA"
    end
    on_intel do
      url "https://github.com/chrisolson/paperprism/releases/download/v#{version}/paperprism-x86_64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_X86_64_DARWIN_SHA"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/chrisolson/paperprism/releases/download/v#{version}/paperprism-aarch64-unknown-linux-musl.tar.gz"
      sha256 "REPLACE_WITH_AARCH64_LINUX_SHA"
    end
    on_intel do
      url "https://github.com/chrisolson/paperprism/releases/download/v#{version}/paperprism-x86_64-unknown-linux-musl.tar.gz"
      sha256 "REPLACE_WITH_X86_64_LINUX_SHA"
    end
  end

  depends_on "ollama" => :recommended

  def install
    bin.install "paperprism", "paperprism-mcp", "paperprism-studio"
    pkgshare.install "README.md"
  end

  def caveats
    <<~EOS
      paperprism stores config and runs in:
        ~/.paperprism/

      Initialize a default config:
        paperprism init

      Local-first defaults expect Ollama on http://localhost:11434.
        brew install ollama && ollama serve

      For Apple Silicon image generation via mflux (optional):
        pip install mflux

      Wire MCP into Claude Code (or other IDE):
        { "mcpServers": { "paperprism": { "command": "paperprism-mcp" } } }
    EOS
  end

  service do
    run [opt_bin/"paperprism-studio", "--bind", "127.0.0.1", "--port", "8721"]
    keep_alive false
    log_path var/"log/paperprism-studio.log"
    error_log_path var/"log/paperprism-studio.err.log"
  end

  test do
    assert_match "paperprism", shell_output("#{bin}/paperprism --version")
    assert_predicate bin/"paperprism-mcp", :exist?
    assert_predicate bin/"paperprism-studio", :exist?
  end
end
