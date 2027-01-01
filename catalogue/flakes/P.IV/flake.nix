{
  description = "Boudoir interaction template: P.IV";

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
        description = "Boudoir interaction template: P.IV";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "P.IV";
        path = "catalogue/templates/P.IV.json";
        revision = "161345a2886bf34def6fe0c5f3441b49c3d19cf10cbe8e0f278faa738a884893";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-P.IV";
        src = ../../templates;
        installPhase = ''
          cp P.IV.json $out
        '';
      };
    };
}
