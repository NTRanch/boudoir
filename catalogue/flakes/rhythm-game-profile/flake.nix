{
  description = "Boudoir haptics template: rhythm-game-profile";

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
        description = "Boudoir haptics template: rhythm-game-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "rhythm-game-profile";
        path = "catalogue/templates/rhythm-game-profile.json";
        revision = "5bdc0835bcad3b170a62cfd617ede0d2ba6eec2ac405a0c10e3ef12ca72f1576";
        source = "openble-ache alignment G3 — game-profile enrolment (ache repo examples/game-profiles)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-rhythm-game-profile";
        src = ../../templates;
        installPhase = ''
          cp rhythm-game-profile.json $out
        '';
      };
    };
}
