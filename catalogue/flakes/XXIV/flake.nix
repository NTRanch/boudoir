{
  description = "Boudoir interaction template: XXIV";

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
        description = "Boudoir interaction template: XXIV";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XXIV";
        path = "catalogue/templates/XXIV.json";
        revision = "ac8e6ac18ca95afe951a838b1f8b717b118874b9fa356e05eaf4a6239104d3d5";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XXIV";
        src = ../../templates;
        installPhase = ''
          cp XXIV.json $out
        '';
      };
    };
}
