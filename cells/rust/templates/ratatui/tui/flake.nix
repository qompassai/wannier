{
  description = "tui — Rust × ratatui framework template";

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
        description = "tui — Rust × ratatui framework template";
        format = "wannier-cell/1";
        framework = "ratatui";
        language = "rust";
        license = "Apache-2.0";
        name = "tui";
        path = "cells/rust/templates/ratatui/tui";
        revision = "cdaec4d89b29bf36faefaa3249c101ed65c54747";
        source = "estate-authored";
        useCase = "tui";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "tui-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
