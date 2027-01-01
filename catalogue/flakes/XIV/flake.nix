{
  description = "Boudoir interaction template: XIV";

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
        description = "Boudoir interaction template: XIV";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XIV";
        path = "catalogue/templates/XIV.json";
        revision = "9705abed8730ff2816c1496cf94798682d8838b21b5cc670959db1fc3319beb9";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XIV";
        src = ../../templates;
        installPhase = ''
          cp XIV.json $out
        '';
      };
    };
}
