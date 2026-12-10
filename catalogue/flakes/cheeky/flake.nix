{
  description = "Boudoir clothing template: cheeky";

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
        description = "Boudoir clothing template: cheeky";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "cheeky";
        path = "catalogue/templates/cheeky.json";
        revision = "d8bbdadad7f02822464ed508d7ccc54d57c329e25bf4a26dc53cee80d86ca5b3";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-cheeky";
        src = ../../templates;
        installPhase = ''
          cp cheeky.json $out
        '';
      };
    };
}
