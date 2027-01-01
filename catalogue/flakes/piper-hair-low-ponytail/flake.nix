{
  description = "Boudoir clothing template: piper-hair-low-ponytail";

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
        description = "Boudoir clothing template: piper-hair-low-ponytail";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "piper-hair-low-ponytail";
        path = "catalogue/templates/piper-hair-low-ponytail.json";
        revision = "44c50e7919a367bcc3ca0a8cf47ae6b746bfe9c0ab277fd59adc3d34ca2ff79f";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-piper-hair-low-ponytail";
        src = ../../templates;
        installPhase = ''
          cp piper-hair-low-ponytail.json $out
        '';
      };
    };
}
