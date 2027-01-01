{
  description = "Boudoir haptics template: maren-haptic-profile";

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
        description = "Boudoir haptics template: maren-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "maren-haptic-profile";
        path = "catalogue/templates/maren-haptic-profile.json";
        revision = "8a5a88dc68b1aab0421b9d391b40a7f842736a87c250348e7e904023332a618e";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-maren-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp maren-haptic-profile.json $out
        '';
      };
    };
}
