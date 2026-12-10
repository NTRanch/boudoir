{
  description = "Boudoir evidence template: one-import-defaults-pattern";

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
        description = "Boudoir evidence template: one-import-defaults-pattern";
        family = "evidence";
        format = "evidence-template/1";
        license = "Apache-2.0";
        name = "one-import-defaults-pattern";
        path = "catalogue/templates/one-import-defaults-pattern.json";
        revision = "199f9c3da968b9e5c9fe3ed1bdea99b7cb0b65bd24f1773adadabad49d11f370";
        source = "one-import pipeline L1";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-one-import-defaults-pattern";
        src = ../../templates;
        installPhase = ''
          cp one-import-defaults-pattern.json $out
        '';
      };
    };
}
