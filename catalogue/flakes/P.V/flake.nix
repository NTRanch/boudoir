{
  description = "Boudoir interaction template: P.V";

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
        description = "Boudoir interaction template: P.V";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "P.V";
        path = "catalogue/templates/P.V.json";
        revision = "9413d930302895d8d0c14435d55bce2ff02a357aa5d56e4f0fbe24eefaa623cd";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-P.V";
        src = ../../templates;
        installPhase = ''
          cp P.V.json $out
        '';
      };
    };
}
