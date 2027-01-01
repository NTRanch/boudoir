{
  description = "Boudoir clothing template: knee-highs";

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
        description = "Boudoir clothing template: knee-highs";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "knee-highs";
        path = "catalogue/templates/knee-highs.json";
        revision = "5f8fa508d3a434f15ed7e14d1861760edb9c9dc177498570f015bd156a6e17b6";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-knee-highs";
        src = ../../templates;
        installPhase = ''
          cp knee-highs.json $out
        '';
      };
    };
}
