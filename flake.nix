{
  description = "An AST-based Markdown parser library";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            cargo
            rustc
            rustfmt
            rust-analyzer
            clippy
            git
          ];

          shellHook = ''
            echo "Parsley Dev Environment Loaded!"
            echo "Cargo: $(cargo --version)"
            echo "Rustc: $(rustc --version)"
          '';
        };
      });
}
