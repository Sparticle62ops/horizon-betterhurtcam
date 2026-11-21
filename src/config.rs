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
//! Upstream `config/BHCConfig.java`, 1:1.
//!
//! Upstream: https://github.com/uku3lig/betterhurtcam (MIT, (c) 2022 uku).

use crate::hurt_cam_type::HurtCamType;
/// Upstream `BHCConfig` (lombok `@Getter @Setter`): the four fields with
/// their defaults and `modifyMultiplier`.
#[derive(Clone, Debug, PartialEq)]
pub struct BhcConfig {
    pub enabled: bool,
    pub multiplier: f64,
    pub heart_blink: bool,
    pub hurt_cam_type: HurtCamType,
}

impl Default for BhcConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            multiplier: 0.3,
            heart_blink: true,
            hurt_cam_type: HurtCamType::YawBased,
        }
    }
}

impl BhcConfig {
    /// `modifyMultiplier(double delta)`.
    pub fn modify_multiplier(&mut self, delta: f64) {
        self.multiplier += delta;
    }
}
