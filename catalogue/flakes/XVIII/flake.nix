{
  description = "Boudoir interaction template: XVIII";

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
        description = "Boudoir interaction template: XVIII";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XVIII";
        path = "catalogue/templates/XVIII.json";
        revision = "5f12a465bd2dda29e1a41f484995fdefe9c062e02e76fec2218699b61ee98d07";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XVIII";
        src = ../../templates;
        installPhase = ''
          cp XVIII.json $out
        '';
      };
    };
}
