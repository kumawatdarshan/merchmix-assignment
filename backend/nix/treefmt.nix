{
  pkgs,
  treefmt-nix,
}:
(treefmt-nix.lib.evalModule pkgs {
  projectRootFile = "flake.nix";
  programs = {
    alejandra.enable = true;
    taplo.enable = true;
    rustfmt.enable = true;
    jsonfmt.enable = true;
    just.enable = true;
  };
}).config.build.wrapper
