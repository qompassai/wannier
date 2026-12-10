{
  description = "vulkan-game-env — SFW game/animation Vulkan environment (derived cell)";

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
        description = "vulkan-game-env — SFW game/animation Vulkan environment (derived cell)";
        format = "wannier-cell/1";
        framework = "none";
        language = "vulkan-game-env";
        license = "Apache-2.0";
        name = "vulkan-game-env";
        path = "cells/vulkan-game-env";
        revision = "9d30c2a5da26ad3f62d74accddf91ba1ed27a01d";
        source = "qompassai/Vulkan@d35dc7d420445f3eb703378fc4cb136db952d23f";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "vulkan-game-env-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
