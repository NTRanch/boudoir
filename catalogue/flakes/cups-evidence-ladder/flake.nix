{
  description = "Boudoir evidence template: cups-evidence-ladder";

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
        description = "Boudoir evidence template: cups-evidence-ladder";
        family = "evidence";
        format = "evidence-template/1";
        license = "Apache-2.0";
        name = "cups-evidence-ladder";
        path = "catalogue/templates/cups-evidence-ladder.json";
        revision = "213e76e574c11fdff1cb9b8248566c7e2baa5c3897cff6859ccfa4272efb6c6e";
        source = "cups evidence lane";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-cups-evidence-ladder";
        src = ../../templates;
        installPhase = ''
          cp cups-evidence-ladder.json $out
        '';
      };
    };
}
