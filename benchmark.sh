#!/bin/bash

# Simple throughput benchmark for the CPU-bound API

GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[0;33m'
NC='\033[0m'

echo -e "${BLUE}=== CPU-Bound API Throughput Benchmark ===${NC}\n"

# Check if server is running
if ! curl -s http://localhost:3000/health > /dev/null 2>&1; then
    echo -e "${YELLOW}Starting server...${NC}"
    cargo run --release &
    SERVER_PID=$!
    sleep 3
fi

# Server info
echo -e "${GREEN}Server Information:${NC}"
curl -s http://localhost:3000/health | jq .
echo

# Create payload file
echo '{"payload": "benchmark_test_data"}' > /tmp/payload.json

echo -e "${BLUE}Running benchmarks...${NC}\n"

# Check if ab is available
if command -v ab &> /dev/null; then
    for c in 8 10 12; do
        echo -e "${YELLOW}Concurrency: $c${NC}"
        ab -n 1000000 -c $c -p /tmp/payload.json -T application/json \
            http://127.0.0.1:3000/process 2>/dev/null | \
            grep -E "Requests per second:|Time per request:" | head -2
        echo
    done
else
    echo "Apache Bench (ab) not found. Install with:"
    echo "  macOS: brew install httpd"
    echo "  Linux: apt-get install apache2-utils"
fi

# Cleanup
rm -f /tmp/payload.json

if [ ! -z "$SERVER_PID" ]; then
    echo -e "\n${YELLOW}Stopping server...${NC}"
    kill $SERVER_PID 2>/dev/null
fi

echo -e "${GREEN}Benchmark complete!${NC}"