# Check and run backend
backend:
    cargo check -p backend
    cargo run -p backend

# Check and run frontend
frontend:
    cargo check -p frontend
    cd frontend && trunk serve

# Check all packages
check:
    cargo check --workspace

# Run both (in parallel - needs separate terminals)
dev:
    @echo "Run 'just backend' in one terminal"
    @echo "Run 'just frontend' in another terminal"