{
  description = "Boudoir interaction template: L-06";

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
        description = "Boudoir interaction template: L-06";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-06";
        path = "catalogue/templates/L-06.json";
        revision = "afa46511c695edc5b9480e5cea641e57c0e464efa8eca8702966562d165f0912";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-06";
        src = ../../templates;
        installPhase = ''
          cp L-06.json $out
        '';
      };
    };
}
