{
  description = "maven-template — folded template cell";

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
        description = "maven-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "maven";
        license = "Apache-2.0";
        name = "maven-template";
        path = "cells/maven-template";
        revision = "fe3eb2b6a951b549383c186577772e96af4aec33";
        source = "qompassai/maven-template@90b0c65b1cec2060b853230cb732f904a293985a";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "maven-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
