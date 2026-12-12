{ pkgs, craneLib }:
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
        ./tests
        ./rust
        ./data/calendar/confirmed
      ];
    };
    nativeCheckInputs = [
      pkgs.clippy
      pkgs.rustfmt
    ];
    preCheck = ''
      cargo fmt --all --check
      cargo clippy --offline --locked --release --all-targets -- -D warnings
    '';
  };
  package = craneLib.buildPackage (
    common
    // {
      cargoArtifacts = craneLib.buildDepsOnly (builtins.removeAttrs common [ "preCheck" ]);
      postInstall = ''
        content="$out/share/elfofera-api"
        mkdir -p "$content/contract"
        "$out/bin/elfofera-api" build --output "$content"
        mv "$content"/{tools,openapi,members}.json "$content/contract/"
      '';
      passthru.contract = "${package}/share/elfofera-api/contract";
    }
  );
in
package
