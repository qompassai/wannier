{
  description = "vulkan — folded template cell";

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
        description = "vulkan — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "vulkan";
        license = "Apache-2.0";
        name = "vulkan";
        path = "cells/vulkan";
        revision = "098ef20d7a18b0e85317056c9aa6d60ececb4fdc";
        source = "qompassai/Vulkan@d35dc7d420445f3eb703378fc4cb136db952d23f";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "vulkan-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
