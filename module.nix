{ package }:
{ config, lib, ... }:
let
  cfg = config.services.elfofera-api;
in
{
  options.services.elfofera-api = {
    enable = lib.mkEnableOption "Elfofera read-only EOE query API";
    port = lib.mkOption {
      type = lib.types.port;
      default = 3000;
    };
    healthPath = lib.mkOption {
      type = lib.types.str;
      readOnly = true;
      default = "/health";
    };
  };
  config = lib.mkIf cfg.enable {
    users.groups.elfofera-api = { };
    users.users.elfofera-api = {
      isSystemUser = true;
      group = "elfofera-api";
    };
    environment.systemPackages = [ package ];
    systemd.services.elfofera-api = {
      description = "Elfofera read-only EOE query API";
      wantedBy = [ "multi-user.target" ];

      serviceConfig = {
        Type = "exec";
        User = "elfofera-api";
        Group = "elfofera-api";
        ExecStart = "${package}/bin/elfofera-api serve --listen 127.0.0.1:${toString cfg.port} --snapshot ${package.snapshot}";
        Restart = "on-failure";
        RestartSec = "5s";
        TimeoutStartSec = "120s";
        MemoryMax = "512M";
        NoNewPrivileges = true;
        PrivateTmp = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        CapabilityBoundingSet = "";
      };
    };
  };
}
