#!/bin/sh
# Regenerate the Go stubs from proto/ with the pinned local plugins.
#
# The plugin versions are the go.mod pins (tool directives):
#   protoc-gen-go       google.golang.org/protobuf v1.36.12
#   protoc-gen-go-grpc  google.golang.org/grpc/cmd/protoc-gen-go-grpc v1.6.2
# They are built into .bin/ from the module graph, so generation is
# offline and identical on every machine with the same go.mod/go.sum.
set -eu
cd "$(dirname "$0")/.."
mkdir -p .bin
GOBIN="$PWD/.bin" go install google.golang.org/protobuf/cmd/protoc-gen-go
GOBIN="$PWD/.bin" go install google.golang.org/grpc/cmd/protoc-gen-go-grpc
PATH="$PWD/.bin:$PATH" buf generate
