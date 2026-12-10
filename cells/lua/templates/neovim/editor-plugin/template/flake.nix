{
  description = "{{ project_name }} - Neovim plugin (Lua)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }:
    let
      supportedSystems = [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ];
      forEachSupportedSystem = f:
        nixpkgs.lib.genAttrs supportedSystems (system:
          f { pkgs = import nixpkgs { inherit system; }; });
    in {
      devShells = forEachSupportedSystem ({ pkgs }: {
        default = pkgs.mkShell {
          # The test environment: the editor itself plus the two
          # lint gates and the publish toolchain. Neovim here tracks
          # nixpkgs; the plugin's floor is >= 0.10.0 and CI pins the
          # stable release exactly (see .github/workflows/ci.yml).
          packages = with pkgs; [
            neovim
            stylua
            luacheck
            lua51Packages.luarocks
            git
          ];
        };
      });
    };
}
