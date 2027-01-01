{
  description = "Boudoir clothing template: petra-outfit-apron-dress";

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
        description = "Boudoir clothing template: petra-outfit-apron-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "petra-outfit-apron-dress";
        path = "catalogue/templates/petra-outfit-apron-dress.json";
        revision = "3f9bfb122eadeb7109a4ed317925596f479b06543838eb42d34be22f2ed25c04";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-petra-outfit-apron-dress";
        src = ../../templates;
        installPhase = ''
          cp petra-outfit-apron-dress.json $out
        '';
      };
    };
}
