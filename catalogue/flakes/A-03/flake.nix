{
  description = "Boudoir interaction template: A-03";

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
        description = "Boudoir interaction template: A-03";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "A-03";
        path = "catalogue/templates/A-03.json";
        revision = "477fa4edefe6af3e110e79d1f82fbee8fe25d8799024f198c2756b0f57105afa";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-A-03";
        src = ../../templates;
        installPhase = ''
          cp A-03.json $out
        '';
      };
    };
}
