{
  description = "cpp — folded language cell";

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
        description = "cpp — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "cpp";
        license = "Apache-2.0";
        name = "cpp";
        path = "cells/cpp";
        revision = "517da0addf5caa356c2e621d8d186f49ee5f86e6";
        source = "qompassai/cpp@d19c6d0048515c9efc5c39270bc486e85047b357";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "cpp-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
