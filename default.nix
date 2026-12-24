{
  pkgs,
  craneLib,
  rustDeps,
}:
let
  manifest = builtins.fromTOML (builtins.readFile ./Cargo.toml);
  common = {
    strictDeps = true;
    cargoExtraArgs = "--locked";
    pname = manifest.package.name;
    inherit (manifest.package) version;
    meta.mainProgram = manifest.package.name;
    src = pkgs.lib.fileset.toSource {
      root = ./.;
      fileset = pkgs.lib.fileset.unions [
        ./Cargo.toml
        ./Cargo.lock
        ./rust
      ];
    };
  };
  deps = rustDeps { inherit common; };
  binary = craneLib.buildPackage deps.releaseArgs;
  checkArgs = deps.checkArgs // {
    src = pkgs.lib.fileset.toSource {
      root = ./.;
      fileset = pkgs.lib.fileset.unions [
        ./Cargo.toml
        ./Cargo.lock
        ./rust
        ./tests
        ./data/calendar/confirmed
      ];
    };
  };
  package =
    pkgs.runCommand "${common.pname}-${common.version}"
      {
        inherit (common) meta;
        passthru = {
          snapshot = "${package}/share/elfofera-api/archive.json";
          contract = "${package}/share/elfofera-api/contract";
        };
      }
      ''
        content="$out/share/elfofera-api"
        mkdir -p "$content/contract"
        ln -s ${binary}/bin "$out/bin"
        "$out/bin/elfofera-api" build --source ${./data/calendar/confirmed} --output "$content"
        mv "$content"/{tools,openapi,members}.json "$content/contract/"
      '';
in
{
  inherit (deps) cache;
  packages.default = package;
  nixosModules.default = import ./module.nix { inherit package; };
  checks = {
    format = craneLib.cargoFmt {
      inherit (common) pname version;
      inherit (checkArgs) src;
    };
    clippy = craneLib.cargoClippy (
      checkArgs // { cargoClippyExtraArgs = "--all-targets -- -D warnings"; }
    );
    tests = craneLib.cargoTest checkArgs;
  };
  devShells.default = craneLib.devShell {
    inputsFrom = [ binary ];
    packages = [ pkgs.nixfmt ];
  };
}
