{ pkgs }:
let
  manifest = builtins.fromTOML (builtins.readFile ./Cargo.toml);
in
pkgs.rustPlatform.buildRustPackage (final: {
  pname = manifest.package.name;
  inherit (manifest.package) version;
  meta.mainProgram = final.pname;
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
  cargoLock.lockFile = ./Cargo.lock;
  nativeCheckInputs = [
    pkgs.clippy
    pkgs.rustfmt
  ];
  preCheck = ''
    cargo fmt --all --check
    cargo clippy --offline --locked --release --target ${pkgs.stdenv.hostPlatform.rust.rustcTarget} --all-targets -- -D warnings
  '';
  postInstall = ''
    content="$out/share/elfofera-api"
    mkdir -p "$content/contract"
    "$out/bin/elfofera-api" build --output "$content"
    mv "$content"/{tools,openapi,members}.json "$content/contract/"
  '';
  passthru.contract = "${final.finalPackage}/share/elfofera-api/contract";
})
