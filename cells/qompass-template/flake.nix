{
  description = "Qompass-Template — folded template cell";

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
        description = "Qompass-Template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "qompass";
        license = "Apache-2.0";
        name = "qompass-template";
        path = "cells/qompass-template";
        revision = "310d1260c48c066d1bad897bbb638d88ea02ec33";
        source = "qompassai/Qompass-Template@3751caf8bd23711bd96b5aae0249d415861dd929";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "qompass-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
