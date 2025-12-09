# Runtime-only Dockerfile for pre-built tfs_visualizer_server binary
# Build the binary locally first with: cargo build --release
# Uses tvs_rust_base with rustls (pure Rust TLS) - no OpenSSL dependency

FROM tfs_rust_base:latest

# Copy the locally built binary from workspace target directory
COPY --chown=appuser:appuser ./target/release/tfs_visualizer_server /usr/local/bin/tfs_visualizer_server

# Default port (override with environment variable)
ENV VISUALIZER_PORT=9001

# Expose default port
EXPOSE 9001

# Run with environment variable
CMD sh -c "tfs_visualizer_server --port ${VISUALIZER_PORT}"
