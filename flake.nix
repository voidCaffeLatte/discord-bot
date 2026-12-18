{
  description = "Package and development environment for discord-bot";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forEachSystem =
        function:
        nixpkgs.lib.genAttrs systems (
          system:
          function (
            import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            }
          )
        );
    in
    {
      packages = forEachSystem (
        pkgs:
        let
          toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          rustPlatform = pkgs.makeRustPlatform {
            cargo = toolchain;
            rustc = toolchain;
          };
        in
        {
          default = rustPlatform.buildRustPackage {
            pname = "discord-bot";
            version = (pkgs.lib.importTOML ./Cargo.toml).workspace.package.version;
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;

            nativeBuildInputs = [ pkgs.pkg-config ];
            buildInputs = [
              pkgs.aws-lc
              pkgs.openssl
            ];

            # The bot reads ./resource from its working directory, so whatever runs it has to place this file there.
            postInstall = ''
              install -Dm444 -t $out/share/discord-bot/resource/locale resource/locale/ja-JP.ftl
            '';

            meta.mainProgram = "discord-bot";
          };
        }
      );

      devShells = forEachSystem (pkgs: {
        default = pkgs.mkShell {
          packages = [
            (pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml)
            pkgs.rust-analyzer
            pkgs.cargo-edit

            pkgs.pkg-config
            pkgs.openssl
            pkgs.libopus

            pkgs.railway
            pkgs.go-task
          ];
        };
      });
    };
}
