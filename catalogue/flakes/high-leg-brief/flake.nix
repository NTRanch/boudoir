{
  description = "Boudoir clothing template: high-leg-brief";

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
        description = "Boudoir clothing template: high-leg-brief";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "high-leg-brief";
        path = "catalogue/templates/high-leg-brief.json";
        revision = "e2d7ebae59fcbeff9e88897afc96746029e1a3b0fe54c0d8a19a503ae95896ae";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-high-leg-brief";
        src = ../../templates;
        installPhase = ''
          cp high-leg-brief.json $out
        '';
      };
    };
}
