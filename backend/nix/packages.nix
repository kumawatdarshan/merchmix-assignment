{
  pkgs,
  craneLib,
  commonArgs,
  cargoArtifacts,
}: let
  cargoToml = builtins.fromTOML (builtins.readFile ../Cargo.toml);
  # For workspaces: .workspace.metadata.crane
  # For single crate: .package
  meta = cargoToml.workspace.metadata.crane;
  pname = meta.name;
  version = meta.version;
in rec {
  default = craneLib.buildPackage (commonArgs
    // {
      inherit version cargoArtifacts pname;
      doCheck = false;

      RUSTFLAGS = "-C link-arg=-fuse-ld=mold -C target-cpu=native";
      CARGO_WORKSPACE_DIR = commonArgs.src;
    });

  docker = let
    bin = "${default}/bin/${pname}";
    runtimeDirs = pkgs.linkFarm "config" [
      # CONVENTION: Contains runtime config
      {
        name = "configuration";
        path = "${commonArgs.src}/configuration";
      }
      # CONVENTION: Standard sqlx migrations dir
      {
        name = "migrations";
        path = "${commonArgs.src}/migrations";
      }
    ];
  in
    pkgs.dockerTools.buildLayeredImage {
      name = pname;
      tag = "latest";
      contents = [runtimeDirs];
      config = {
        Entrypoint = [bin];
        ExposedPorts."8000/tcp" = {};
      };
    };
}
