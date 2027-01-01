{
  description = "Boudoir clothing template: garter-belt";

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
        description = "Boudoir clothing template: garter-belt";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "garter-belt";
        path = "catalogue/templates/garter-belt.json";
        revision = "e5d319bca5e87bec1763bd281128033654ece8c90278d8537ee39a738785ffec";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-garter-belt";
        src = ../../templates;
        installPhase = ''
          cp garter-belt.json $out
        '';
      };
    };
}
