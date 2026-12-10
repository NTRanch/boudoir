{
  description = "Boudoir clothing template: c-string";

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
        description = "Boudoir clothing template: c-string";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "c-string";
        path = "catalogue/templates/c-string.json";
        revision = "918f2139c69d861cac1710292e49b20da5a5194254ff2b19b0e141f107a2c358";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-c-string";
        src = ../../templates;
        installPhase = ''
          cp c-string.json $out
        '';
      };
    };
}
