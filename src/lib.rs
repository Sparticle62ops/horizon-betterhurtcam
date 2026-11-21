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
//! betterhurtcam for Horizon: the mod API wiring of the upstream config.
//!
//! The 1:1 logic core lives in `better_hurt_cam.rs`: `BetterHurtCam` with the
//! config manager, `MixinGameRenderer`'s three `bobHurt` handler bodies
//! (the intensity multiplier, the cancel, the hurt-cam type) and fabric
//! `MixinHud`'s hearts-blink gate.
//!
//! The mod API wires the original's config as settings so Horizon's
//! Options > Mods page holds it, same defaults and lang keys: `enabled`,
//! `heartBlink` and `type`. The multiplier is a free double upstream (the
//! F6/F7 keys move it by 0.1) and the pinned API has no free-double setting
//! kind, so it stays in the config file, the way upstream ships it. The three
//! upstream keys register on Options > Controls and read per client tick.
//!
//! Known seams (engine-stage): the vanilla hurt cam (`GameRenderer.bobHurt`)
//! and the hearts' blink argument inside the vanilla player-health layer have
//! no mod API surface, and no surface sends the action-bar overlay the
//! multiplier keys show. The handler bodies run from the settings; the
//! vanilla cam renders untouched until a surface lands.
use std::cell::RefCell;

use mod_api::{self, ClientHost, RegistrationContext, Registrar, SettingSpec};

mod better_hurt_cam;
mod config;
mod hurt_cam_type;

use better_hurt_cam::BetterHurtCam;
use config::BhcConfig;
use hurt_cam_type::{HurtCamType, HURT_CAM_TYPE_LABELS};

/// The mod's id: its settings' namespace.
const MOD_ID: &str = "betterhurtcam";

thread_local! {
    static STATE: RefCell<BetterHurtCam> = RefCell::new(BetterHurtCam::new());
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl mod_api::Hooks for Mod {
    /// The original's config fields registered as settings, same defaults and
    /// lang keys, plus the three upstream keys.
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        let cfg = BhcConfig::default();
        let _ = registrar.register_setting(SettingSpec::toggle(
            "enabled",
            "betterhurtcam.option.enabled",
            cfg.enabled,
        ));
        let _ = registrar.register_setting(SettingSpec::toggle(
            "heart_blink",
            "betterhurtcam.option.heartBlink",
            cfg.heart_blink,
        ));
        let mut hurt_cam_type = SettingSpec::choice(
            "type",
            "betterhurtcam.option.type",
            HURT_CAM_TYPE_LABELS,
            cfg.hurt_cam_type.index(),
        );
        hurt_cam_type.tooltip = Some("betterhurtcam.option.type.tooltip".to_string());
        let _ = registrar.register_setting(hurt_cam_type);
        // The multiplier stays in the config file: upstream's strength input
        // is a free double and the pinned API has no free-double setting kind.
        // The three upstream keys, under the upstream category.
        for (id, key, label) in [
            ("toggle", "key.keyboard.f8", "key.betterhurtcam.toggle"),
            ("plus", "key.keyboard.f7", "key.betterhurtcam.plus"),
            ("minus", "key.keyboard.f6", "key.betterhurtcam.minus"),
        ] {
            registrar.register_key_mapping(
                mod_api::KeyRegistration::new(id, key)
                    .label(label)
                    .category("key.category.betterhurtcam.key"),
            );
        }
    }

    /// The upstream keybinds, every client tick: F8 toggles the hurt cam, F7
    /// and F6 move the multiplier by 0.1 and report the new value on the
    /// action bar. The settings read back into the config the handlers run on.
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut mod_api::ClientTickPreEvent) {
        STATE.with(|cell| {
            let mut cam = cell.borrow_mut();
            if let Some(b) = host.setting_bool("enabled") {
                cam.config.enabled = b;
            }
            if let Some(b) = host.setting_bool("heart_blink") {
                cam.config.heart_blink = b;
            }
            if let Some(i) = host.setting_choice("type") {
                cam.config.hurt_cam_type = HurtCamType::from_index(i as usize);
            }
            if host.consume_click(MOD_ID, "toggle") {
                cam.toggle();
            }
            if host.consume_click(MOD_ID, "plus") {
                let _message = cam.plus();
                // The overlay send waits on the mod API's action-bar surface.
            }
            if host.consume_click(MOD_ID, "minus") {
                let _message = cam.minus();
            }
        });
    }
}
