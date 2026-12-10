{
  description = "Python — folded language cell";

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
        description = "Python — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "python";
        license = "Apache-2.0";
        name = "python";
        path = "cells/python";
        revision = "fcabd880eb0f66a8e27e87aebe9b4d1357cbe59c";
        source = "qompassai/Python@f5a82146c92aa40daf11bf704bf6852913478a4e";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "python-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
