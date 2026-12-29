{
  description = "The Marlin compiler";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  outputs = { nixpkgs, ... }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      eachSystem = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      devShells = eachSystem (pkgs:
        let
          llvm = pkgs.llvmPackages_18;
        in
        {
          # everything for working on the compiler: `nix develop`
          default = pkgs.mkShell {
            packages = with pkgs; [
              cargo
              rustc
              rustfmt

              llvm.llvm.dev     # provides llvm-config
              llvm.lld

              libffi
              zlib
              ncurses
              libxml2
              pkg-config

              gh
              nodejs            # provides npm, for the VS Code extension
            ];

            # REQUIRED: tells llvm-sys exactly which llvm-config to use
            LLVM_SYS_181_PREFIX = llvm.llvm.dev;
            LLVM_CONFIG_PATH = "${llvm.llvm.dev}/bin/llvm-config";

            # lets rust-analyzer find the standard library
            RUST_SRC_PATH = pkgs.rustPlatform.rustLibSrc;
          };

          # only what the documentation needs: `nix develop .#docs`
          docs = pkgs.mkShell {
            packages = [ pkgs.mdbook ];
          };
        });
    };
}
