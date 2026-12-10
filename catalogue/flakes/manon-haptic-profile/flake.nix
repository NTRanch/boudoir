{
  description = "Boudoir haptics template: manon-haptic-profile";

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
        description = "Boudoir haptics template: manon-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "manon-haptic-profile";
        path = "catalogue/templates/manon-haptic-profile.json";
        revision = "a48636fa05cd22696caba6a9796e67a08b09c9ce0b861324a7ebf8c9edcd8f9e";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-manon-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp manon-haptic-profile.json $out
        '';
      };
    };
}
