#!/bin/bash
echo "========================================="
echo "      Tiny RL - Polished Demo           "
echo "========================================="

# Colors for output
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

cd "$(dirname "$0")/.."

# Build if needed
if [ ! -f target/release/tiny-rl ]; then
    echo -e "${BLUE}Building project...${NC}"
    cargo build --release
fi

echo -e "\n${GREEN}=== 1. GridWorld (Simple) ===${NC}"
echo "Training 30 episodes with visualization..."
./target/release/tiny-rl train --env grid --episodes 30 --plot --verbose

echo -e "\n${GREEN}=== 2. Maze Navigation ===${NC}"
echo "Training 100 episodes with logging..."
./target/release/tiny-rl train --env maze --episodes 100 --plot --log-csv maze_results.csv

echo -e "\n${GREEN}=== 3. CliffWalking (Dangerous!) ===${NC}"
echo "Training 150 episodes (this may take a moment)..."
./target/release/tiny-rl train --env cliff --episodes 150 --plot

echo -e "\n${GREEN}=== 4. Interactive Demo ===${NC}"
echo "Running GridWorld demo (Ctrl+C to stop)..."
./target/release/tiny-rl demo --env grid --model model.bin

echo -e "\n${GREEN}=== 5. Performance Test ===${NC}"
./target/release/tiny-rl test --env grid --model model.bin --episodes 5

echo -e "\n${GREEN}=========================================${NC}"
echo "Demo complete! Check the following files:"
echo "  - maze_results.csv (training metrics)"
echo "  - model.bin (trained model)"
echo -e "=========================================${NC}"
