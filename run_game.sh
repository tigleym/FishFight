#!/bin/bash
export SDL2_DIR="/opt/homebrew/opt/sdl2"
export LDFLAGS="-L/opt/homebrew/opt/sdl2/lib"
export CPPFLAGS="-I/opt/homebrew/opt/sdl2/include"
export LIBRARY_PATH="/opt/homebrew/opt/sdl2/lib:$LIBRARY_PATH"

./target/release/fishfight