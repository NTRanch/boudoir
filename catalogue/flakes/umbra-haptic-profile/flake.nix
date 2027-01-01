{
  description = "Boudoir haptics template: umbra-haptic-profile";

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
        description = "Boudoir haptics template: umbra-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "umbra-haptic-profile";
        path = "catalogue/templates/umbra-haptic-profile.json";
        revision = "48db35d4cc1a5f939a9fe6f0172c7e49c625cba2bf363bb6138fc2e1a92a4aa3";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-umbra-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp umbra-haptic-profile.json $out
        '';
      };
    };
}
