{
  description = "elfofera-api";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable-small";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      package = import ./package.nix { inherit pkgs; };
    in
    {
      packages.${system}.default = package;
      checks.${system}.default = package;
      formatter.${system} = pkgs.writeShellApplication {
        name = "format-elfofera-api";
        runtimeInputs = with pkgs; [
          cargo
          nixfmt
          rustfmt
        ];
        text = ''
          nixfmt flake.nix package.nix
          cargo fmt
        '';
      };
    };
}
