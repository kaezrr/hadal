{
  description = "A very basic flake";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, fenix, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      fenixPkgs = fenix.packages.${system};
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          # Rust
          (fenixPkgs.complete.withComponents [
            "cargo"
            "clippy"
            "rustc"
            "rust-src"
            "rust-analyzer"
            "rustfmt"
            "rustc-codegen-cranelift-preview"
          ])

          # Alternate linker
          mold

          # Shader Tools
          shader-slang

          # Vulkan
          vulkan-tools
        ];

        env.RUSTFLAGS = builtins.concatStringsSep " " [
          "-C link-arg=-fuse-ld=mold"
          "-C link-args=-Wl,-rpath,${
            pkgs.lib.makeLibraryPath [
              pkgs.wayland
              pkgs.vulkan-loader
              pkgs.libxkbcommon
            ]
          }"
        ];
      };
    };
}
