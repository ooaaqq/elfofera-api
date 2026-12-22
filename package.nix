{
  pkgs,
  craneLib,
  devChecks,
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
  args = common // {
    doInstallCargoArtifacts = false;
    cargoArtifacts = craneLib.buildDepsOnly (common // { doCheck = false; });
  };
  binary = craneLib.buildPackage (args // { doCheck = false; });
  checkArgs = devChecks common;
  checks = checkArgs // {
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
          inherit binary;
          snapshot = "${package}/share/elfofera-api/archive.json";
          contract = "${package}/share/elfofera-api/contract";
          checks = {
            format = craneLib.cargoFmt {
              inherit (common) pname version;
              inherit (checks) src;
            };
            clippy = craneLib.cargoClippy (
              checks // { cargoClippyExtraArgs = "--all-targets -- -D warnings"; }
            );
            tests = craneLib.cargoTest checks;
          };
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
package
