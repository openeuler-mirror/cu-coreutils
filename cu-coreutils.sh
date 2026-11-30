#!/bin/bash

# Setup script for cu-coreutils

# Add source command to ~/.bashrc if not already present
if ! grep -q "source /usr/share/cu-coreutils/setup-aliases.sh" ~/.bashrc; then
    echo "source /usr/share/cu-coreutils/setup-aliases.sh" >> ~/.bashrc
fi

# Show success message
echo "cu-coreutils setup completed!"
