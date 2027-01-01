{
  description = "web-3d-app — TypeScript × Three.js framework template";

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
        copyrightHolder = "Qompass AI";
        description = "web-3d-app — TypeScript × Three.js framework template";
        format = "wannier-cell/1";
        framework = "threejs";
        language = "typescript";
        license = "Apache-2.0";
        name = "web-3d-app";
        path = "cells/typescript/templates/threejs/web-3d-app";
        revision = "ff5219cec6f7e08e669a095042b8e6e1c9d4873c";
        source = "estate-authored";
        useCase = "web-3d-app";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "web-3d-app-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
