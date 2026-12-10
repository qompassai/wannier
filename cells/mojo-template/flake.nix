{
  description = "mojo-template — folded template cell";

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
        description = "mojo-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "mojo";
        license = "Apache-2.0";
        name = "mojo-template";
        path = "cells/mojo-template";
        revision = "5962479c8f1db8da9ec161430dd8b0d52f4418a9";
        source = "qompassai/mojo-template@e0b29f3f6ccbe95b07ac5f7c33d375bb47ab584f";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "mojo-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
