{
  description = "Bevy 2D game (Rust)";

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
          # The Rust toolchain itself comes from the repo's
          # rust-toolchain pin via rustup; the shell provides the
          # system libraries Bevy's window/render stack links
          # (winit, wgpu, udev, ALSA) on Linux.
          packages = with pkgs; [
            rustup
            pkg-config
            git
          ] ++ pkgs.lib.optionals pkgs.stdenv.isLinux (with pkgs; [
            udev
            alsa-lib
            vulkan-loader
            libxkbcommon
            wayland
            libX11
            libXcursor
            libXi
            libXrandr
          ]);
          LD_LIBRARY_PATH = pkgs.lib.optionalString pkgs.stdenv.isLinux
            (pkgs.lib.makeLibraryPath (with pkgs; [
              vulkan-loader
              libxkbcommon
              wayland
              libX11
            ]));
        };
      });
    };
}
