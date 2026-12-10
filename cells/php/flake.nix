{
  description = "php — folded language cell";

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
        description = "php — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "php";
        license = "Apache-2.0";
        name = "php";
        path = "cells/php";
        revision = "a4607a050803ea7b6e9b5a9c042d3095ffabfbd3";
        source = "qompassai/php@3c05fdf975812e90b3e84149c615fa9ce73de2c9";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "php-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
