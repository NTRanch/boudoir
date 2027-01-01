{
  description = "Boudoir clothing template: hiphugger";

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
        description = "Boudoir clothing template: hiphugger";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "hiphugger";
        path = "catalogue/templates/hiphugger.json";
        revision = "c12221bfbc6801afb4c7ada120dd16fe1d586de863e40feb67c3b3290b94a390";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-hiphugger";
        src = ../../templates;
        installPhase = ''
          cp hiphugger.json $out
        '';
      };
    };
}
