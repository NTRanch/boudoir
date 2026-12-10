{
  description = "Boudoir drama template: hypnosis2-drama-structure";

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
        description = "Boudoir drama template: hypnosis2-drama-structure";
        family = "drama";
        format = "drama-template/1";
        license = "Apache-2.0";
        name = "hypnosis2-drama-structure";
        path = "catalogue/templates/hypnosis2-drama-structure.json";
        revision = "75dd023ae027f97c4c7c08bcc9da939ca80feee61eae248d3b8c5e3032d40b3e";
        source = "hypnosis2 programme (DramaForge-1, tranche T2; T4 spec freeze)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-hypnosis2-drama-structure";
        src = ../../templates;
        installPhase = ''
          cp hypnosis2-drama-structure.json $out
        '';
      };
    };
}
