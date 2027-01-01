/*
    Copyright (C) 2026 The AiQuokkaWannabe Authors <https://github.com/ai-quokka-wannabe/master-control>

    This program is free software: you can redistribute it and/or modify it under the terms of
    the GNU General Public License as published by the Free Software Foundation, either version
    3 of the License, or (at your option) any later version.

    This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY;
    without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
    See the GNU General Public License for more details.

    You should have received a copy of the GNU General Public License along with this program.
    If not, see <https://www.gnu.org/licenses/>.
*/

//! The world's fields. A source contributes once to each medium before the mouths feed.
//! Each medium knows its own cells, units and law of diffusion. The body supplies its organs.
//! Every organ then samples the same step, at the pose in the row sent to the host.

use crate::food::{Head, Orb};
use crate::physics::SplitMix64;

/// Visit the sources once, in placement order. The index names the cell laid out for this
/// orb at world start, so an eaten orb must keep its place even when it gives nothing.
pub(crate) fn emit(orbs: &[Orb], mut add: impl FnMut(usize, &Orb)) {
    for (index, orb) in orbs.iter().enumerate() {
        if orb.present() {
            add(index, orb);
        }
    }
}

/// One row per field sense. The medium measures distance, including which neighbours a wall
/// cuts off. The organ turns what reaches it into a reading. The dimensions are the body's
/// organ count and the channels read at each organ, in the order the letter carries them.
pub(crate) struct Sense<F, const ORGANS: usize, const CHANNELS: usize> {
    pub organs: fn(&Head<'_>) -> [[f32; 3]; ORGANS],
    pub at: fn(&F, [f32; 3]) -> [f64; CHANNELS],
    pub response: fn(f64, &mut SplitMix64) -> f32,
    /// Reserve a disjoint run of noise slots so adding a sense moves no earlier draw.
    pub first_slot: usize,
}

impl<F, const ORGANS: usize, const CHANNELS: usize> Sense<F, ORGANS, CHANNELS> {
    pub(crate) fn reading_seed(&self, seed: u64, tick: u64, organ: usize, channel: usize) -> u64 {
        let slot = (self.first_slot + organ * CHANNELS + channel) as u64 + 1;
        SplitMix64(
            seed ^ tick.wrapping_mul(0xD1B5_4A32_D192_ED03)
                ^ slot.wrapping_mul(0xABC9_8388_FB8F_AC03),
        )
        .next_u64()
    }

    pub(crate) fn sample(
        &self,
        field: Option<&F>,
        head: &Head<'_>,
        seed: u64,
        tick: u64,
    ) -> [[f32; CHANNELS]; ORGANS] {
        let Some(field) = field else {
            return [[0.0; CHANNELS]; ORGANS];
        };
        let points = (self.organs)(head);
        std::array::from_fn(|organ| {
            let values = (self.at)(field, points[organ]);
            std::array::from_fn(|channel| {
                let mut draws = SplitMix64(self.reading_seed(seed, tick, organ, channel));
                (self.response)(values[channel], &mut draws)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::{Body, FIRST_BODY};

    #[test]
    fn two_organs_with_two_channels_read_their_own_points_and_slots() {
        // A test field with two known values at the mouth, using the same two draws
        // as the right amphid's first two receptors. No organ of smell is involved.
        let probe = Sense::<[[f32; 3]; 2], 2, 2> {
            organs: |head| [head.mouth, head.body.position],
            at: |points, point| {
                if point == points[0] {
                    [1.0, 2.0]
                } else {
                    assert_eq!(point, points[1]);
                    [3.0, 4.0]
                }
            },
            response: |value, draws| (value + draws.next_unit()) as f32,
            first_slot: 8,
        };
        let body = Body::standing_at(1.0, 2.0, 0.0, FIRST_BODY);
        let head = Head::of(&body);
        let expected = [0, 1].map(|channel| {
            let seed = crate::odour::reading_seed(17, 93, 1, channel);
            (1.0 + channel as f64 + SplitMix64(seed).next_unit()) as f32
        });
        let points = [head.mouth, body.position];
        assert_ne!(points[0], points[1]);
        let readings = probe.sample(Some(&points), &head, 17, 93);
        assert_eq!(readings[0], expected);
        // Slots 10 and 11, calculated independently from the recorded seed and tick.
        assert_eq!(readings[1].map(f32::to_bits), [0x4040082d, 0x409befb1]);
        assert_eq!(probe.sample(None, &head, 17, 93), [[0.0; 2]; 2]);
    }
}
