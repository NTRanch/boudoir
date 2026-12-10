{
  description = "Boudoir clothing template: half-slip";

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
        description = "Boudoir clothing template: half-slip";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "half-slip";
        path = "catalogue/templates/half-slip.json";
        revision = "5b4ba0094c5c096664dd438349f38ba32396e556d979cb6265c1f504caaa2778";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-half-slip";
        src = ../../templates;
        installPhase = ''
          cp half-slip.json $out
        '';
      };
    };
}
