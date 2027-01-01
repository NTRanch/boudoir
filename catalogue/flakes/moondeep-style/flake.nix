{
  description = "MoonDeep";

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
        description = "MoonDeep";
        family = "style-template";
        format = "moondeep-style/1";
        license = "Apache-2.0";
        name = "moondeep-style";
        path = "catalogue/templates/moondeep-style.json";
        revision = "2f853cc2875479f136b71c93ec4ffa4f794d0c0c6c1a686010f1e46d79d47beb";
        source = "style-templates lane 20261204 (the rev5 keeper-census method of the Desperado restyle, generalised on Owner commission)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-moondeep-style";
        src = ../../templates;
        installPhase = ''
          cp moondeep-style.json $out
        '';
      };
    };
}
