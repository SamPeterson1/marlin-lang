#!/usr/bin/env bash
# Builds a Marlin program for the NUCLEO-H723ZG, as build/stm32.elf and build/stm32.bin.
# Usage: stm32/build.sh [program.mar]
set -euo pipefail

program=$(realpath "${1:-$(dirname "$0")/demo.mar}")
cd "$(dirname "$0")/.."
mkdir -p build

cargo run --quiet -p marlinc -- "$program"

target=(-mcpu=cortex-m7 --filetype=obj)
llc -mtriple=thumbv7em-none-eabihf "${target[@]}" build/output.ll -o build/stm32.o
llvm-mc -triple=thumbv7em-none-eabihf "${target[@]}" stm32/startup.s -o build/startup.o
ld.lld -T stm32/link.ld build/startup.o build/stm32.o -o build/stm32.elf
llvm-objcopy -O binary build/stm32.elf build/stm32.bin

echo "built build/stm32.bin ($(stat -c %s build/stm32.bin) bytes)"
