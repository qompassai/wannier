{
  description = "containers-template — folded template cell";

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
        description = "containers-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "containers";
        license = "Apache-2.0";
        name = "containers-template";
        path = "cells/containers-template";
        revision = "b47729561c2199f6ef7288b005cb588ea43b6850";
        source = "qompassai/containers-template@9e6a61a5edbfef244e3663f154c8350afbf7f774";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "containers-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
