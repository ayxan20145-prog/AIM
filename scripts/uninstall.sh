#!/usr/bin/env bash
set -e

NAME="aim"

echo "Removing $NAME..."

sudo rm -f "/usr/local/bin/$NAME"

echo "Done!"
