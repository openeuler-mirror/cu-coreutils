#!/bin/bash

# Uninstall script for cu-coreutils

# Remove source command from ~/.bashrc if present
if grep -q "source /usr/share/cu-coreutils/setup-aliases.sh" ~/.bashrc; then
    sed -i '/source \/usr\/share\/cu-coreutils\/setup-aliases.sh/d' ~/.bashrc
fi

# Show success message
echo "cu-coreutils uninstall completed!"
