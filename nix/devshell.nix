{
  perSystem =
    {
      config,
      self',
      inputs',
      pkgs,
      ...
    }:
    let
      nciOutputs = config.nci.outputs;
    in
    {
      pre-commit = {
        settings.hooks = {
          statix.enable = true;
          commitizen.enable = true;
          nixfmt-rfc-style.enable = true;
          rustfmt.enable = true;
          markdownlint = {
            enable = true;
            settings.configuration = {
              line-length = false;
            };
          };
        };
        check.enable = true;
      };
      devShells.default = pkgs.mkShell {
        inputsFrom = [
          config.pre-commit.devShell
          nciOutputs."project".devShell
        ];
        buildInputs = with pkgs; [
          gtk4
          pkg-config
        ];
      };
    };
}
