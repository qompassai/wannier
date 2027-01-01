{
  description = "typescript — folded language cell";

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
        description = "typescript — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "typescript";
        license = "Apache-2.0";
        name = "typescript";
        path = "cells/typescript";
        revision = "5078c53018f8e988f70fc4fd773b793c6ecd2ac0";
        source = "qompassai/typescript@cb77051809601974623bce98811481e361756b62";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "typescript-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
