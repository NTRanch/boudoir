{
  description = "Boudoir interaction template: XI";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
    in
    {
      metadata = {
        copyrightHolder = "Nice Thoughts Ranch";
        description = "Boudoir interaction template: XI";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XI";
        path = "catalogue/templates/XI.json";
        revision = "d409dbb9e9ab0490ed9054edb3772cd1f742ed0e5d712adc86d57594400adb8b";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XI";
        src = ../../templates;
        installPhase = ''
          cp XI.json $out
        '';
      };
    };
}
