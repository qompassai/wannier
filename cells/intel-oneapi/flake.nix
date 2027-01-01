{
  description = "intel-oneapi — Intel oneAPI/OpenVINO environment (derived cell)";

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
        description = "intel-oneapi — Intel oneAPI/OpenVINO environment (derived cell)";
        format = "wannier-cell/1";
        framework = "none";
        language = "intel-oneapi";
        license = "Apache-2.0";
        name = "intel-oneapi";
        path = "cells/intel-oneapi";
        revision = "17d833cccf6b490f06cf932bd571f3731b4d241a";
        source = "qompassai/intel@a359a2866218520f95b77ce640b15d6667912711";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "intel-oneapi-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
