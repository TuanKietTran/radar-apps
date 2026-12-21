#!/bin/sh
# Run .github/workflows/ci.yml locally under act, reusing host Rust toolchains.
set -eu
cd "$(dirname "$0")/.."
exec act -W .github/workflows/ci.yml \
  -P ubuntu-latest=catthehacker/ubuntu:act-latest --pull=false \
  --container-options '-v /home/shin/.cargo:/root/.cargo -v /home/shin/.rustup:/root/.rustup' \
  --env PATH=/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin "$@"
