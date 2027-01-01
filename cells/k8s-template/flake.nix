{
  description = "k8s-template — folded template cell";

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
        description = "k8s-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "k8s";
        license = "Apache-2.0";
        name = "k8s-template";
        path = "cells/k8s-template";
        revision = "a94f3ceeaa85594676b058d6fd93be493c727b6a";
        source = "qompassai/k8s-template@98cd72e61c3c78980b51a5c47daa2bfab459b1ac";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "k8s-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
