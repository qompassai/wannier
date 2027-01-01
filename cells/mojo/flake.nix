{
  description = "Mojo — folded language cell";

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
        description = "Mojo — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "mojo";
        license = "Apache-2.0";
        name = "mojo";
        path = "cells/mojo";
        revision = "4b96b8aba4ab70502838102301b9ddf3d77fca7d";
        source = "qompassai/Mojo@f2bd5091655060372324dcbd14eda0616ddb0565";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "mojo-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
