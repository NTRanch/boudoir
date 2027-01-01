{
  description = "Boudoir clothing template: v-string";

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
        description = "Boudoir clothing template: v-string";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "v-string";
        path = "catalogue/templates/v-string.json";
        revision = "bafb8cb0213c2e4e8babf29f32dfdd245369cba307050ec0e1e42c521dc6f306";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-v-string";
        src = ../../templates;
        installPhase = ''
          cp v-string.json $out
        '';
      };
    };
}
