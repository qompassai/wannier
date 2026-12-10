{
  description = "markdown — folded language cell";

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
        description = "markdown — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "markdown";
        license = "Apache-2.0";
        name = "markdown";
        path = "cells/markdown";
        revision = "75fb693d89ad9111c02bebc64adecd33422b3350";
        source = "qompassai/markdown@9b35b1ee153109d35c33c5aa15508e7c0c697346";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "markdown-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
