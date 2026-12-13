{
  description = "clap-cli-tool — Rust × clap cli-tool wannier cell";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
    in
    {
      metadata = {
        copyrightHolder = "Nice Thoughts Ranch";
        description = "clap-cli-tool — Rust × clap cli-tool wannier cell";
        format = "wannier-cell/1";
        framework = "clap";
        language = "rust";
        license = "Apache-2.0";
        name = "clap-cli-tool";
        path = "cells/rust/templates/clap/cli-tool";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "cli-tool";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "clap-cli-tool-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
