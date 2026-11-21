# horizon-betterhurtcam (1:1 port)

Exact 1:1 Rust translation of [betterhurtcam](https://github.com/uku3lig/betterhurtcam)
(uku3lig, MIT) for Horizon.

Upstream logic: `BetterHurtCam.java`, `mixin/MixinGameRenderer.java` (the three
`bobHurt` injections: the intensity multiplier, the cancel, the hurt-cam type)
and fabric `mixin/MixinHud.java` (the hearts-blink gate), carried 1:1 in
`src/better_hurt_cam.rs` with the config from `config/BHCConfig.java` and
`config/HurtCamType.java`.

Built as a source-only .hmod on the current SDK (Horizon f00125f, mixins
e59da909). The mod API wires the original's config as settings (enabled,
heartBlink, type; the multiplier stays in the config file, the way upstream
ships it) and the three upstream keys on Options > Controls.

Known seam (engine-stage): the vanilla hurt cam (`GameRenderer.bobHurt`) and
the hearts' blink argument inside the vanilla player-health layer have no mod
API surface, and no surface sends the action-bar overlay the multiplier keys
show; the handler bodies run from the settings until one lands.

Ported by sparticle.

## License

Upstream betterhurtcam is Copyright (c) 2022 uku, MIT. This port carries the
upstream license and credit per the port policy.
