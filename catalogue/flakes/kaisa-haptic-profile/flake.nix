{
  description = "Boudoir haptics template: kaisa-haptic-profile";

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
        description = "Boudoir haptics template: kaisa-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "kaisa-haptic-profile";
        path = "catalogue/templates/kaisa-haptic-profile.json";
        revision = "5d27915fbbc37347b2f12701ea98125720cf86e93472dbccc27d8bb4c85875f6";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-kaisa-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp kaisa-haptic-profile.json $out
        '';
      };
    };
}
