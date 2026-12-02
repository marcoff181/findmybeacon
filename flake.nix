{
  description = "ESP32-C3 Rust dev shell";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
    }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ (import rust-overlay) ];
      };
      toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
    in
    {
      devShells."${system}".default = pkgs.mkShell {
        packages = with pkgs; [
          toolchain
          esp-generate
          espflash # flash + serial monitor
          probe-rs-tools # optional: debugging over the built-in USB-JTAG
          pkg-config
          # systemd # libudev, needed by espflash/probe-rs if built from source
        ];
      };
    };
}
