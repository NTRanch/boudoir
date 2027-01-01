{
  description = "Boudoir clothing template: sloane-outfit-black-halter-dress";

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
        description = "Boudoir clothing template: sloane-outfit-black-halter-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "sloane-outfit-black-halter-dress";
        path = "catalogue/templates/sloane-outfit-black-halter-dress.json";
        revision = "b7922545434199c1cc606dd099561e45997babd9692e8c24a94337bae527323d";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-sloane-outfit-black-halter-dress";
        src = ../../templates;
        installPhase = ''
          cp sloane-outfit-black-halter-dress.json $out
        '';
      };
    };
}
