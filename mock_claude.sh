#!/bin/bash
# Mock interactive session for testing tmux-based agent-tree.
# Simulates a claude session that outputs progress, then exits.

echo "Starting mock agent session..."
sleep 1

echo "Analyzing project structure..."
sleep 1

echo "> Reading src/main.rs"
sleep 0.5
echo "  OK"
sleep 0.5

echo "I'll start by examining the project structure to understand the codebase."
sleep 1

echo "> Grep: pattern='fn authenticate' path='src/'"
sleep 0.8
echo "  Found: src/auth.rs:15"
sleep 0.5

echo "Found the authenticate function. I'll now refactor it to use the new pattern."
sleep 1

echo "> Edit: src/auth.rs"
sleep 0.8
echo "  OK - File edited successfully"
sleep 0.5

echo ""
echo "The refactoring is complete. I've updated the auth module."
echo "Session finished."
