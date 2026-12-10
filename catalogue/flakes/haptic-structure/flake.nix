{
  description = "Boudoir haptics template: haptic-structure";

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
        description = "Boudoir haptics template: haptic-structure";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "haptic-structure";
        path = "catalogue/templates/haptic-structure.json";
        revision = "6e78da94561ba0c26c25103a16ac24103da3c2bf19f270c54ac926cfc4ecbc10";
        source = "openble-ache alignment G2 — haptics family landing";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-haptic-structure";
        src = ../../templates;
        installPhase = ''
          cp haptic-structure.json $out
        '';
      };
    };
}
