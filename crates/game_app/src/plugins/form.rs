//! The form of an Evoly: which of the ten it has grown into, and the spots that show
//! how far it is within it. Both follow from the number of its motor genes.

use bevy::prelude::Color;
use domain_simulation::Evoly;

/// The forms an Evoly grows through: a new one every ten motor genes.
pub(crate) const FORMS: usize = 10;
/// The spots on an Evoly's back, on amber and in the refuge.
const SPOTS: Color = Color::srgb_u8(0x7d, 0x3f, 0x0a);
const SPOTS_HOME: Color = Color::srgb_u8(0x1f, 0x6b, 0x42);
/// The cells of the sheet of states: exhausted, dazed, attacking, slain, stuck in tar.
pub(crate) const STATES: u32 = 5;
pub(crate) const STATE_SLAIN: usize = 3;
pub(crate) const STATE_TAR: usize = 4;
/// The most spots a back carries, and the cells per row of their sheet.
pub(crate) const MOST_SPOTS: usize = 9;

/// The form of an Evoly with this many motor genes, from 1: a new one every ten genes,
/// and the tenth for everything beyond.
pub(crate) fn form(genes: usize) -> usize {
    genes.saturating_add(9).checked_div(10).unwrap_or(1).clamp(1, FORMS)
}

/// The spots that show how far an Evoly has grown within its form: one per gene above
/// the first of the form, nine at most - and nine beyond a hundred genes.
pub(crate) fn spots(genes: usize) -> usize {
    if genes > FORMS.saturating_mul(10) {
        return MOST_SPOTS;
    }
    genes.saturating_sub(1).checked_rem(10).unwrap_or(0).min(MOST_SPOTS)
}

/// Where the pictures of a form are, below `assets/`.
pub(crate) fn form_folder(form: usize) -> String {
    format!("evoly/form_{:02}", form.clamp(1, FORMS))
}

/// How an Evoly is built: the number of its motor genes and its vitality.
pub(crate) type Build = (usize, f32);

/// The colour of the spots: dark on amber, green in the refuge.
pub(crate) const fn mark_color(sheltered: bool) -> Color {
    if sheltered { SPOTS_HOME } else { SPOTS }
}

/// How an Evoly is built: its motor genes and its vitality.
pub(crate) fn build(evoly: &Evoly) -> Build {
    (evoly.genome().motor().len(), evoly.genome().temperament().vitality.get())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_evoly_takes_a_new_form_every_ten_motor_genes_and_a_spot_for_each_between() {
        let forms = [0, 1, 10, 11, 20, 21, 55, 90, 91, 100, 101, 250].map(form);
        assert_eq!(forms, [1, 1, 1, 2, 2, 3, 6, 9, 10, 10, 10, 10], "a form per ten genes");
        let grown = [0, 1, 2, 10, 11, 15, 20, 91, 100, 101, 250].map(spots);
        assert_eq!(grown, [0, 0, 1, 9, 0, 4, 9, 0, 9, 9, 9], "a spot per gene within the form");
        assert_eq!(form_folder(1), "evoly/form_01", "the first folder");
        assert_eq!(form_folder(10), "evoly/form_10", "the last");
        assert_eq!(form_folder(0), "evoly/form_01", "never a folder that is not there");
        assert_ne!(mark_color(true), mark_color(false), "spots change colour in the refuge");
    }
}
