{
  description = "vulkan-template — folded template cell";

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
        description = "vulkan-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "vulkan";
        license = "Apache-2.0";
        name = "vulkan-template";
        path = "cells/vulkan-template";
        revision = "9406c16dd3c6bccd1f2cba0a8dfe9de42efe4626";
        source = "qompassai/vulkan-template@0ee08d72e1875a2eef5eb3da72deb7bd38365a0d";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "vulkan-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
