{
  description = "Boudoir interaction template: XII";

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
        description = "Boudoir interaction template: XII";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XII";
        path = "catalogue/templates/XII.json";
        revision = "ab2eb9416cb9b62555670e4854dfca05304830cd5cbb9869ad39216f6f1aabaf";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XII";
        src = ../../templates;
        installPhase = ''
          cp XII.json $out
        '';
      };
    };
}
