#!/bin/bash

# Sentinel Quick Start Script
# This script helps you get started with Sentinel development

set -e

echo "🚀 Sentinel Quick Start"
echo "======================="
echo ""

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust is not installed!"
    echo "   Please install Rust from https://rustup.rs"
    exit 1
fi

echo "✅ Rust is installed ($(rustc --version))"

# Check if config exists
if [ ! -f "sentinel.toml" ]; then
    echo "📝 Creating sentinel.toml from example..."
    cp sentinel.example.toml sentinel.toml
    echo "   Please edit sentinel.toml to customize your configuration"
fi

# Set development environment variables
export SENTINEL__DATABASE__URL="${SENTINEL__DATABASE__URL:-sqlite://./sentinel.db}"
export SENTINEL__SECURITY__SECRET_KEY="${SENTINEL__SECURITY__SECRET_KEY:-dev-secret-key}"
export RUST_LOG="${RUST_LOG:-sentinel=debug,tower_http=info}"

echo ""
echo "🔧 Configuration:"
echo "   Database: $SENTINEL__DATABASE__URL"
echo "   Log Level: $RUST_LOG"
echo ""

# Build the project
echo "🔨 Building Sentinel..."
cargo build

echo ""
echo "✨ Setup complete!"
echo ""
echo "To run Sentinel:"
echo "  cargo run"
echo ""
echo "To test the API:"
echo "  ./test_ingestion.sh"
echo ""
echo "To run in release mode:"
echo "  cargo build --release"
echo "  ./target/release/sentinel"
echo ""
echo "To use Docker:"
echo "  docker-compose up -d"
echo ""
