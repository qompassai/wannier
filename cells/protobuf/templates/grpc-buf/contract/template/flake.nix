{
  description = "Protobuf contract surface (Buf + gRPC-Go)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }:
    let
      supportedSystems = [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ];
      forEachSupportedSystem = f:
        nixpkgs.lib.genAttrs supportedSystems (system:
          f { pkgs = import nixpkgs { inherit system; }; });
    in {
      devShells = forEachSupportedSystem ({ pkgs }: {
        default = pkgs.mkShell {
          # Buf and protoc are the contract toolchain; Go builds the
          # generated stubs and the plugins (the plugin versions of
          # record are the go.mod pins, built by scripts/gen.sh —
          # the nixpkgs plugin packages are deliberately not used).
          packages = with pkgs; [ buf protobuf go git ];
        };
      });
    };
}
