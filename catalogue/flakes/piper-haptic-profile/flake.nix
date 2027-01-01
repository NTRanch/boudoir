{
  description = "Boudoir haptics template: piper-haptic-profile";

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
        description = "Boudoir haptics template: piper-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "piper-haptic-profile";
        path = "catalogue/templates/piper-haptic-profile.json";
        revision = "4bfabd2bb54a4e4d7f00285ae24a09f14232491574afa043cf2eb1ea680ecf8a";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-piper-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp piper-haptic-profile.json $out
        '';
      };
    };
}
