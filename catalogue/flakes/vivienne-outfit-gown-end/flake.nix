{
  description = "Boudoir clothing template: vivienne-outfit-gown-end";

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
        description = "Boudoir clothing template: vivienne-outfit-gown-end";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "vivienne-outfit-gown-end";
        path = "catalogue/templates/vivienne-outfit-gown-end.json";
        revision = "cdf9b74cc66587ffc28a93c4b4c9e656f4a6331a266376938a97a9292ad8b4e9";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-vivienne-outfit-gown-end";
        src = ../../templates;
        installPhase = ''
          cp vivienne-outfit-gown-end.json $out
        '';
      };
    };
}
