{
  description = "Boudoir clothing template: wrenna-hair-braid";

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
        description = "Boudoir clothing template: wrenna-hair-braid";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "wrenna-hair-braid";
        path = "catalogue/templates/wrenna-hair-braid.json";
        revision = "54342ef460ea29fb33e8ec910d015d754789ce6b59bc838b82f84d7788ebca62";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-wrenna-hair-braid";
        src = ../../templates;
        installPhase = ''
          cp wrenna-hair-braid.json $out
        '';
      };
    };
}
