#!/bin/bash
# LBrowser launcher - runs with X11 backend for Wayland compatibility
cd "$(dirname "$0")"
GDK_BACKEND=x11 ./target/release/lbrowser "$@"
