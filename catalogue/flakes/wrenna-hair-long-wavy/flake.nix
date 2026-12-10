{
  description = "Boudoir clothing template: wrenna-hair-long-wavy";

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
        description = "Boudoir clothing template: wrenna-hair-long-wavy";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "wrenna-hair-long-wavy";
        path = "catalogue/templates/wrenna-hair-long-wavy.json";
        revision = "dc27d849c1485e1ee35c1901cf0dc49223333d22583368d9d7e3936dd866dcb3";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-wrenna-hair-long-wavy";
        src = ../../templates;
        installPhase = ''
          cp wrenna-hair-long-wavy.json $out
        '';
      };
    };
}
