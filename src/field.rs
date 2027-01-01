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
//! Each medium knows its own cells, units and law of diffusion.

use crate::food::Orb;

/// Visit the sources once, in placement order. The index names the cell laid out for this
/// orb at world start, so an eaten orb must keep its place even when it gives nothing.
pub(crate) fn emit(orbs: &[Orb], mut add: impl FnMut(usize, &Orb)) {
    for (index, orb) in orbs.iter().enumerate() {
        if orb.present() {
            add(index, orb);
        }
    }
}
