{
  description = "Boudoir haptics template: katya-haptic-profile";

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
        description = "Boudoir haptics template: katya-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "katya-haptic-profile";
        path = "catalogue/templates/katya-haptic-profile.json";
        revision = "90f864a999d2a1d57ab7b64e804d5afe93d4cd7fdd60fcdba6e9156f179ee1c6";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-katya-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp katya-haptic-profile.json $out
        '';
      };
    };
}
