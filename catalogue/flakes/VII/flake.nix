{
  description = "Boudoir interaction template: VII";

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
        description = "Boudoir interaction template: VII";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "VII";
        path = "catalogue/templates/VII.json";
        revision = "17dbf2ee12c712c0e6d5dbfdb36425e039a74c9277615da5d7417807596d6965";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-VII";
        src = ../../templates;
        installPhase = ''
          cp VII.json $out
        '';
      };
    };
}
