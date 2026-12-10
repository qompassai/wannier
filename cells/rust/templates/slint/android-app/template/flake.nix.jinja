{
  description = "{{ project_name }} — Rust × Slint Android app dev shell";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let pkgs = nixpkgs.legacyPackages.${system};
      in {
        devShells.default = pkgs.mkShell {
          # The Android SDK/NDK itself is estate-managed outside Nix
          # (ANDROID_HOME / ANDROID_NDK_HOME); this shell provides
          # the host toolchain and the JDK cargo-apk shells out to.
          buildInputs = with pkgs; [
            cargo
            rustc
            rustfmt
            clippy
            pkg-config
            fontconfig
            jdk17
          ];
        };
      });
}
