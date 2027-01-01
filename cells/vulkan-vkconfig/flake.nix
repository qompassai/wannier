{
  description = "vulkan-vkconfig — vkconfig presets for Vulkan game/animation development (derived cell)";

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
        description = "vulkan-vkconfig — vkconfig presets for Vulkan game/animation development (derived cell)";
        format = "wannier-cell/1";
        framework = "none";
        language = "vulkan-vkconfig";
        license = "Apache-2.0";
        name = "vulkan-vkconfig";
        path = "cells/vulkan-vkconfig";
        revision = "51f411ec8625667be79cf96f4998ab1b6e2fe2ed";
        source = "qompassai/Vulkan@d35dc7d420445f3eb703378fc4cb136db952d23f";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "vulkan-vkconfig-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
