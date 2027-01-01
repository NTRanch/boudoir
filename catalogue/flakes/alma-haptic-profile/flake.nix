{
  description = "Boudoir haptics template: alma-haptic-profile";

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
        description = "Boudoir haptics template: alma-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "alma-haptic-profile";
        path = "catalogue/templates/alma-haptic-profile.json";
        revision = "3475a7026fb36a72dcc0dcfc1db53db467f9f0ba0d8caa5558f3c40fd56d381a";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-alma-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp alma-haptic-profile.json $out
        '';
      };
    };
}
