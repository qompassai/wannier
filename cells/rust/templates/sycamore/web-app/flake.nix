{
  description = "sycamore-web-app — Rust × Sycamore web-app wannier cell";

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
        description = "sycamore-web-app — Rust × Sycamore web-app wannier cell";
        format = "wannier-cell/1";
        framework = "sycamore";
        language = "rust";
        license = "Apache-2.0";
        name = "sycamore-web-app";
        path = "cells/rust/templates/sycamore/web-app";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "web-app";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "sycamore-web-app-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
