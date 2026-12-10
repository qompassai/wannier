{
  description = "hyprland-template — folded template cell";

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
        description = "hyprland-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "hyprland";
        license = "Apache-2.0";
        name = "hyprland-template";
        path = "cells/hyprland-template";
        revision = "c14886a07a0f497126b0d7672ad0c61723f523f6";
        source = "qompassai/hyprland-template@4f097eb79ee6b9d3cfb4596e78ba21e1407ba71c";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "hyprland-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
