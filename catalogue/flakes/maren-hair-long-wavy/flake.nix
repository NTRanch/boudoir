{
  description = "Boudoir clothing template: maren-hair-long-wavy";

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
        description = "Boudoir clothing template: maren-hair-long-wavy";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "maren-hair-long-wavy";
        path = "catalogue/templates/maren-hair-long-wavy.json";
        revision = "dea76e645d3fcd72bb6891be92d86c5f0b1a0da374a4496782476895ff7450a9";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-maren-hair-long-wavy";
        src = ../../templates;
        installPhase = ''
          cp maren-hair-long-wavy.json $out
        '';
      };
    };
}
