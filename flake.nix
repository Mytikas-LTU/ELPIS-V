{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  outputs = {nixpkgs, ...}: let
    exportEspSh = "~/.rustup/toolchains/esp/export-esp.sh";
    system = "x86_64-linux";
    pkgs = nixpkgs.legacyPackages.${system};
    nativeBuildInputs = with pkgs; [
      rustup
      espflash
    ];
  in {
    devShells.${system}.default = pkgs.mkShell {
      inherit nativeBuildInputs;
      shellHook = ''
        ${pkgs.espup}/bin/espup install -f ${exportEspSh}
        . ${exportEspSh}
      '';
    };
  };
}
