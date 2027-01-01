{
  description = "Boudoir clothing template: solenne-outfit-sarashi";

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
        description = "Boudoir clothing template: solenne-outfit-sarashi";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "solenne-outfit-sarashi";
        path = "catalogue/templates/solenne-outfit-sarashi.json";
        revision = "04572a9919fbdc065adfebe58c938d5faf1e443e93137a8ea8b5e42fc2ab69fc";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-solenne-outfit-sarashi";
        src = ../../templates;
        installPhase = ''
          cp solenne-outfit-sarashi.json $out
        '';
      };
    };
}
