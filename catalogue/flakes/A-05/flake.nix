{
  description = "Boudoir interaction template: A-05";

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
        description = "Boudoir interaction template: A-05";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "A-05";
        path = "catalogue/templates/A-05.json";
        revision = "bc2f91f61cc59ac1d01db63cc19a7d25fa8c67f36c54e700aa10ef924e2381c2";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-A-05";
        src = ../../templates;
        installPhase = ''
          cp A-05.json $out
        '';
      };
    };
}
