{
  perSystem =
    { config, ... }:
    let
      nciOutputs = config.nci.outputs;
    in
    {
      packages.default = nciOutputs."desktop-shell".packages.release;
      apps.default = {
        program = "${config.packages.default}/bin/desktop-shell";
      };
    };
}
