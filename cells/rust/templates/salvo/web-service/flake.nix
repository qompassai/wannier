{
  description = "salvo-web-service — Rust \u00d7 Salvo web-service wannier cell";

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
        description = "salvo-web-service — Rust \u00d7 Salvo web-service wannier cell";
        format = "wannier-cell/1";
        framework = "salvo";
        language = "rust";
        license = "Apache-2.0";
        name = "salvo-web-service";
        path = "cells/rust/templates/salvo/web-service";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "web-service";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "salvo-web-service-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
