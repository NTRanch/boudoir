{
  description = "Boudoir interaction template: VI";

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
        description = "Boudoir interaction template: VI";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "VI";
        path = "catalogue/templates/VI.json";
        revision = "1a64449bf9ede365db99d942635f0769f121a2a6d7184fb2ea5c7e0b98ddb3b7";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-VI";
        src = ../../templates;
        installPhase = ''
          cp VI.json $out
        '';
      };
    };
}
