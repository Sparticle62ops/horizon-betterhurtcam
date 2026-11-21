/*
 * betterhurtcam — a Horizon Rust port of uku3lig/betterhurtcam
 * (https://github.com/uku3lig/betterhurtcam).
 *
 * Copyright (c) 2022 uku
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in
 * all copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
 * THE SOFTWARE.
 */
//! Upstream `BetterHurtCam.java`, `mixin/MixinGameRenderer.java` and fabric
//! `mixin/MixinHud.java`, 1:1.
//!
//! Upstream: https://github.com/uku3lig/betterhurtcam (MIT, (c) 2022 uku).
//!
//! `MixinGameRenderer`'s three injections run their exact handler bodies
//! against the config; the vanilla hurt cam (`GameRenderer.bobHurt`) itself
//! has no mod API surface yet, so the injection sites stay a seam. The same
//! goes for fabric `MixinHud.renderHearts`, which changes the hearts' blink
//! argument inside the vanilla player-health layer.
use crate::config::BhcConfig;
use crate::hurt_cam_type::HurtCamType;

/// Upstream `BetterHurtCam` (the config manager's config plus the keybind
/// actions) and the two mixins' handler bodies.
#[derive(Clone, Debug, PartialEq)]
pub struct BetterHurtCam {
    /// `BetterHurtCam.getManager().getConfig()`.
    pub config: BhcConfig,
}

/// The styled overlay message `getMultiplierText()` builds: the literal
/// prefix and the `"%.2f"` value with `ChatFormatting.BOLD` and
/// `ChatFormatting.DARK_AQUA`.
#[derive(Clone, Debug, PartialEq)]
pub struct MultiplierMessage {
    pub prefix: String,
    pub value: String,
    pub bold: bool,
    pub dark_aqua: bool,
}

impl BetterHurtCam {
    pub fn new() -> Self {
        Self { config: BhcConfig::default() }
    }
}

impl Default for BetterHurtCam {
    fn default() -> Self {
        Self::new()
    }
}

impl BetterHurtCam {
    /// `MixinGameRenderer.changeBobIntensity` (`@ModifyArg` on
    /// `GameRenderer.bobHurt`, index 1): the vanilla intensity scales by the
    /// config's multiplier.
    pub fn change_bob_intensity(&self, value: f32) -> f32 {
        (self.config.multiplier * f64::from(value)) as f32
    }

    /// `MixinGameRenderer.disableHurtCam` (`@Inject` on `bobHurt` at HEAD,
    /// cancellable): whether the vanilla hurt cam runs this frame.
    pub fn vanilla_hurt_cam_runs(&self) -> bool {
        self.config.enabled
    }

    /// `MixinGameRenderer.changeHurtCamType` (`@WrapOperation` on `bobHurt`'s
    /// `CameraEntityRenderState.hurtDir` GETFIELD): the old (1.19.3 and lower)
    /// type flattens the direction to 0, the yaw-based type keeps it.
    pub fn change_hurt_cam_type(&self, original: f32) -> f32 {
        match self.config.hurt_cam_type {
            HurtCamType::Old => 0.0,
            HurtCamType::YawBased => original,
        }
    }

    /// fabric `MixinHud.renderHearts` (`@ModifyArg` on
    /// `Hud.extractPlayerHealth`'s `extractHearts` call): the hearts blink
    /// only when the config's heartBlink allows it.
    pub fn render_hearts(&self, blinking: bool) -> bool {
        blinking && self.config.heart_blink
    }

    /// `Ukutils.registerToggleBind(toggle, ...)`: the F8 key flips `enabled`.
    pub fn toggle(&mut self) {
        self.config.enabled = !self.config.enabled;
    }

    /// The plus key (`key.betterhurtcam.plus`, F7): `modifyMultiplier(0.1)`,
    /// `saveConfig()`, then the overlay message.
    pub fn plus(&mut self) -> MultiplierMessage {
        self.config.modify_multiplier(0.1);
        self.save_config();
        self.multiplier_message()
    }

    /// The minus key (`key.betterhurtcam.minus`, F6): `modifyMultiplier(-0.1)`,
    /// `saveConfig()`, then the overlay message.
    pub fn minus(&mut self) -> MultiplierMessage {
        self.config.modify_multiplier(-0.1);
        self.save_config();
        self.multiplier_message()
    }

    /// `ConfigManager.saveConfig()`: the config persists through the game's
    /// settings store; the multiplier stays in the config file, the way
    /// upstream ships it.
    fn save_config(&self) {}

    /// `getMultiplierText()`.
    pub fn multiplier_message(&self) -> MultiplierMessage {
        MultiplierMessage {
            prefix: "Hurtcam multiplier modified to ".to_string(),
            value: format!("{:.2}", self.config.multiplier),
            bold: true,
            dark_aqua: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_upstream() {
        let cam = BetterHurtCam::new();
        assert!(cam.config.enabled);
        assert!((cam.config.multiplier - 0.3).abs() < f64::EPSILON);
        assert!(cam.config.heart_blink);
        assert_eq!(cam.config.hurt_cam_type, HurtCamType::YawBased);
    }

    #[test]
    fn modify_multiplier_moves_by_the_delta() {
        let mut cam = BetterHurtCam::new();
        cam.config.modify_multiplier(0.1);
        assert!((cam.config.multiplier - 0.4).abs() < f64::EPSILON);
        cam.config.modify_multiplier(-0.1);
        assert!((cam.config.multiplier - 0.3).abs() < f64::EPSILON);
    }

    #[test]
    fn bob_intensity_scales_by_the_multiplier() {
        let cam = BetterHurtCam::new();
        assert!((cam.change_bob_intensity(10.0) - 3.0).abs() < 1e-4);
    }

    #[test]
    fn a_disabled_hurt_cam_cancels() {
        let mut cam = BetterHurtCam::new();
        assert!(cam.vanilla_hurt_cam_runs());
        cam.config.enabled = false;
        assert!(!cam.vanilla_hurt_cam_runs());
    }

    #[test]
    fn the_old_type_flattens_the_direction() {
        let mut cam = BetterHurtCam::new();
        assert!((cam.change_hurt_cam_type(7.0) - 7.0).abs() < 1e-4);
        cam.config.hurt_cam_type = HurtCamType::Old;
        assert!(cam.change_hurt_cam_type(7.0).abs() < 1e-4);
    }

    #[test]
    fn the_hearts_blink_only_when_heart_blink_allows() {
        let cam = BetterHurtCam::new();
        assert!(cam.render_hearts(true));
        assert!(!cam.render_hearts(false));
        let mut cam = BetterHurtCam::new();
        cam.config.heart_blink = false;
        assert!(!cam.render_hearts(true));
    }

    #[test]
    fn the_keys_step_the_multiplier_by_a_tenth_and_report_it() {
        let mut cam = BetterHurtCam::new();
        let msg = cam.plus();
        assert!((cam.config.multiplier - 0.4).abs() < f64::EPSILON);
        assert_eq!(msg.prefix, "Hurtcam multiplier modified to ");
        assert_eq!(msg.value, "0.40");
        assert!(msg.bold && msg.dark_aqua);
        let msg = cam.minus();
        assert!((cam.config.multiplier - 0.3).abs() < f64::EPSILON);
        assert_eq!(msg.value, "0.30");
    }

    #[test]
    fn the_type_enum_carries_the_upstream_names_and_keys() {
        assert_eq!(HurtCamType::Old.name(), "old");
        assert_eq!(HurtCamType::Old.translation_key(), "betterhurtcam.type.old");
        assert_eq!(HurtCamType::YawBased.name(), "yaw_based");
        assert_eq!(HurtCamType::YawBased.translation_key(), "betterhurtcam.type.yawBased");
    }
}
