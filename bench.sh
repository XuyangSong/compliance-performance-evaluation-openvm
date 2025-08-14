#!/bin/bash

set -xe

echo "Building..."

cargo openvm build
cargo openvm keygen

echo "Proving..."

# time cargo openvm prove app
time cargo openvm prove stark