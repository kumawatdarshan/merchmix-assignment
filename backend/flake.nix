{
  description = "Project Name";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";

    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    crane.url = "github:ipetkov/crane";

    # Remove these two if you don't use services
    process-compose-flake.url = "github:Platonic-Systems/process-compose-flake";
    services-flake.url = "github:juspay/services-flake";
  };

  outputs = {
    self,
    nixpkgs,
    fenix,
    flake-utils,
    crane,
    treefmt-nix,
    process-compose-flake,
    services-flake,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (system: let
      pkgs = import nixpkgs {
        inherit system;
        overlays = [fenix.overlays.default];
      };

      craneLib = crane.mkLib pkgs;

      # ── Source filtering ─────────────────────────────────
      # Add non-Rust paths needed at build time
      unfilteredRoot = ./.;
      src = pkgs.lib.fileset.toSource {
        root = unfilteredRoot;
        fileset = pkgs.lib.fileset.unions (
          [(craneLib.fileset.commonCargoSources unfilteredRoot)]
          ++ builtins.filter builtins.pathExists [
            ./migrations
            # ./configuration
            ./.sqlx
          ]
        );
      };

      commonArgs = {
        inherit src;
        strictDeps = true;
        buildInputs = [];
        nativeBuildInputs = with pkgs; [sqlx-cli pkg-config];
        SQLX_OFFLINE = "true";
      };

      cargoArtifacts = craneLib.buildDepsOnly commonArgs;

      formatter = import ./nix/treefmt.nix {inherit pkgs treefmt-nix;};
    in {
      inherit formatter;

      packages = import ./nix/packages.nix {inherit pkgs craneLib commonArgs cargoArtifacts;};
      checks = import ./nix/checks.nix {inherit craneLib commonArgs cargoArtifacts;};

      devShells = import ./nix/devshell.nix {
        inherit pkgs formatter;
        inherit (commonArgs) buildInputs nativeBuildInputs;

        devServices = import ./nix/services.nix {inherit pkgs process-compose-flake services-flake;};
      };
    });
}
