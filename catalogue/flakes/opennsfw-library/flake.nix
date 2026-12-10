{
  description = "OpenNSFW Library — NTRanch audio primitives";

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
        description = "OpenNSFW Library — NTRanch audio primitives";
        family = "skill";
        format = "skill-record/1";
        license = "Apache-2.0";
        name = "opennsfw-library";
        path = "catalogue/templates/opennsfw-library.json";
        revision = "13eadd48169da8b054119aba9a472f80fd9f0ac9c5deaabbe24812f93bee7aa4";
        source = "estate skill census — boudoir cookbook fold";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-opennsfw-library";
        src = ../../templates;
        installPhase = ''
          cp opennsfw-library.json $out
        '';
      };
    };
}
