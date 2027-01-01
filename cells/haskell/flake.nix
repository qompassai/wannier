{
  description = "haskell — folded language cell";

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
        description = "haskell — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "haskell";
        license = "Apache-2.0";
        name = "haskell";
        path = "cells/haskell";
        revision = "5bd38714046482d520e968d8c8543a721b8de5a2";
        source = "qompassai/haskell@d53fe0b108e2edc1c0a21df6b05b38214f45afbd";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "haskell-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
