{
  pkgs,
  buildInputs,
  nativeBuildInputs,
  formatter,
  devServices ? null,
  preCommitCheck ? null,
}: {
  default = pkgs.mkShell {
    inherit buildInputs nativeBuildInputs;

    packages =
      (with pkgs; [
        # ── Rust tooling ──
        just
        curlie
        cargo-watch
        cargo-nextest
        cargo-hakari
        cargo-expand

        # ── Project-specific ── (edit these)
        bunyan-rs
      ])
      ++ [formatter]
      ++ pkgs.lib.optionals (devServices != null) [devServices];

    # ── Environment variables ── (edit these)
    DATABASE_URL = "sqlite:./data/data.db";

    shellHook = pkgs.lib.optionalString (preCommitCheck != null) preCommitCheck.shellHook;
  };
}
