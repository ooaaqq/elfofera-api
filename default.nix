{
  pkgs,
  craneLib,
  rustDeps,
}:
let
  manifest = builtins.fromTOML (builtins.readFile ./Cargo.toml);
  fs = pkgs.lib.fileset;
  sources = fs.unions [
    ./Cargo.toml
    ./Cargo.lock
    ./rust
  ];
  common = {
    strictDeps = true;
    cargoExtraArgs = "--locked";
    pname = manifest.package.name;
    inherit (manifest.package) version;
    meta.mainProgram = manifest.package.name;
    src = fs.toSource {
      root = ./.;
      fileset = sources;
    };
  };
  deps = rustDeps { inherit common; };
  binary = craneLib.buildPackage deps.releaseArgs;
  checkArgs = deps.checkArgs // {
    src = fs.toSource {
      root = ./.;
      fileset = fs.unions [
        sources
        ./tests
      ];
    };
  };
  # Consumers of the API schema only need the executable.
  contract = pkgs.runCommand "elfofera-contract" { } ''
    ${binary}/bin/elfofera-api contract --output "$out"
  '';
  package =
    pkgs.runCommand "${common.pname}-${common.version}"
      {
        inherit (common) meta;
        passthru = {
          snapshot = "${package}/share/elfofera-api/archive.json";
          inherit contract;
        };
      }
      ''
        content="$out/share/elfofera-api"
        mkdir -p "$content"
        ln -s ${binary}/bin "$out/bin"
        "$out/bin/elfofera-api" build --source ${./data/calendar/confirmed} --output "$content"
        for file in tools.json openapi.json members.json; do
          cmp "$content/$file" "${contract}/$file"
          rm "$content/$file"
        done
        ln -s ${contract} "$content/contract"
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
    tests = craneLib.cargoTest (
      checkArgs
      // {
        src = fs.toSource {
          root = ./.;
          fileset = fs.unions [
            sources
            ./tests
            ./data/calendar/confirmed
          ];
        };
      }
    );
  };
  devShells.default = craneLib.devShell {
    inputsFrom = [ binary ];
    packages = [ pkgs.nixfmt ];
  };
}
