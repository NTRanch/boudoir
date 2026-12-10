{
  description = "Boudoir interaction template: L-07";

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
        description = "Boudoir interaction template: L-07";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-07";
        path = "catalogue/templates/L-07.json";
        revision = "517e7fb74d260626916bafff6d485962ba674f54be97ea726fa40e84a5afe14d";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-07";
        src = ../../templates;
        installPhase = ''
          cp L-07.json $out
        '';
      };
    };
}
