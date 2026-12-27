#!/usr/bin/env bash
set -euo pipefail

head=$1
base=$(git -C scripts merge-base origin/main "origin/$head")

git -C scripts worktree add --detach ../base "$base"
git -C scripts worktree add --detach ../head "origin/$head"

python -m venv venv
venv/bin/pip install -q maturin numpy pillow playwright

for side in base head; do
  git -C "$side" log -1 --oneline
  (cd "$side" && ../venv/bin/maturin build -q --release -i ../venv/bin/python -o "../dist-$side")
  mkdir -p "pkg-$side"
  unzip -q "dist-$side"/*.whl -d "pkg-$side"
done
