{
  description = "Ache scene request — present, arm through ache, submit";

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
        description = "Ache scene request — present, arm through ache, submit";
        family = "cookbook";
        format = "cookbook/1";
        license = "Apache-2.0";
        name = "ache-scene-request";
        path = "catalogue/templates/ache-scene-request.json";
        revision = "70c85d3881bfc2ca1e58235d102c44cd4ff7e9962ce19aed0c4cb4c54bc4175b";
        source = "boudoir cookbook fold (Owner ruling 2026-12-01)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-ache-scene-request";
        src = ../../templates;
        installPhase = ''
          cp ache-scene-request.json $out
        '';
      };
    };
}
