{
  description = "Boudoir interaction template: XXI";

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
        description = "Boudoir interaction template: XXI";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XXI";
        path = "catalogue/templates/XXI.json";
        revision = "0cdbebbd7e88e15b7491d221116d19d1e7236c27bd329a4a736f473486728e28";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XXI";
        src = ../../templates;
        installPhase = ''
          cp XXI.json $out
        '';
      };
    };
}
