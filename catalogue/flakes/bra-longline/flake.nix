{
  description = "Boudoir clothing template: bra-longline";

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
        description = "Boudoir clothing template: bra-longline";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "bra-longline";
        path = "catalogue/templates/bra-longline.json";
        revision = "6e3f202965ce028c77f7b125e175c009e4fdc20a9df417a5e2567047b16ab227";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bra-longline";
        src = ../../templates;
        installPhase = ''
          cp bra-longline.json $out
        '';
      };
    };
}
