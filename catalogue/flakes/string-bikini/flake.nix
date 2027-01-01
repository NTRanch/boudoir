{
  description = "Boudoir clothing template: string-bikini";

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
        description = "Boudoir clothing template: string-bikini";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "string-bikini";
        path = "catalogue/templates/string-bikini.json";
        revision = "c61fe3e4d43dee2038b2e1a03f023012549f94db40109da8031a9fcbf8f3b8c5";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-string-bikini";
        src = ../../templates;
        installPhase = ''
          cp string-bikini.json $out
        '';
      };
    };
}
