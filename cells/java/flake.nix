{
  description = "java — folded language cell";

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
        description = "java — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "java";
        license = "Apache-2.0";
        name = "java";
        path = "cells/java";
        revision = "06d787abd40f5a0a2e27a036d0d4cbd7bc6247b7";
        source = "qompassai/java@13b63ed914ad2306a237a2b93662227b61a6573d";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "java-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
