{
  description = "Boudoir haptics template: assigned-binding-game-profile";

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
        description = "Boudoir haptics template: assigned-binding-game-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "assigned-binding-game-profile";
        path = "catalogue/templates/assigned-binding-game-profile.json";
        revision = "bdcaa168ac444a225b5d173ea576b09d74717cf874622c672a3857c65e4af4bf";
        source = "openble-ache alignment G3 — game-profile enrolment (ache repo examples/game-profiles)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-assigned-binding-game-profile";
        src = ../../templates;
        installPhase = ''
          cp assigned-binding-game-profile.json $out
        '';
      };
    };
}
