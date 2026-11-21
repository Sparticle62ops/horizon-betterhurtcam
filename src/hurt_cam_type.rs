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
//! Upstream `config/HurtCamType.java`, 1:1.
///
/// Upstream: https://github.com/uku3lig/betterhurtcam (MIT, (c) 2022 uku).
/// Upstream `HurtCamType` (`StringTranslatable`): the two values with their
/// `name` and `translationKey`, in enum order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HurtCamType {
    Old,
    YawBased,
}

/// The choice labels, in enum order, keyed by the enum's translation keys.
pub const HURT_CAM_TYPE_LABELS: [&str; 2] = [
    "betterhurtcam.type.old",
    "betterhurtcam.type.yawBased",
];

impl HurtCamType {
    /// The `name` field.
    pub fn name(self) -> &'static str {
        match self {
            Self::Old => "old",
            Self::YawBased => "yaw_based",
        }
    }

    /// The `translationKey` field.
    pub fn translation_key(self) -> &'static str {
        match self {
            Self::Old => "betterhurtcam.type.old",
            Self::YawBased => "betterhurtcam.type.yawBased",
        }
    }

    /// The value's index in enum order (the cycling option's).
    pub fn index(self) -> usize {
        match self {
            Self::Old => 0,
            Self::YawBased => 1,
        }
    }

    /// The value at an index in enum order.
    pub fn from_index(i: usize) -> Self {
        match i {
            0 => Self::Old,
            _ => Self::YawBased,
        }
    }
}
