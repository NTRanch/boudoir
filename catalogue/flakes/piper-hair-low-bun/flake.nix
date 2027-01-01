{
  description = "Boudoir clothing template: piper-hair-low-bun";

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
        description = "Boudoir clothing template: piper-hair-low-bun";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "piper-hair-low-bun";
        path = "catalogue/templates/piper-hair-low-bun.json";
        revision = "92754663d6aa6dd8e878be9c3b13eccd2adb5b3044a5bbe59175073e31552c2f";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-piper-hair-low-bun";
        src = ../../templates;
        installPhase = ''
          cp piper-hair-low-bun.json $out
        '';
      };
    };
}
