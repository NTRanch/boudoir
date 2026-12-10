{
  description = "Boudoir interaction template: II";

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
        description = "Boudoir interaction template: II";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "II";
        path = "catalogue/templates/II.json";
        revision = "fe2f18da652bb48e6e3056b8edc7cfd7865cf149c4e5b8f0009100fc7edf338a";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-II";
        src = ../../templates;
        installPhase = ''
          cp II.json $out
        '';
      };
    };
}
