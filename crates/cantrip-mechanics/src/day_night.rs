//! What cards say of day and night (CR 732), whose designation the core keeps: `Game::become_day` and `become_night` change it, and
//! `triggers::DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY` watches it.

use cantrip_api::*;

/// "If it's neither day nor night, it becomes day as this [permanent] enters" (CR 603.6d, 614.12, 732.1), as a card's `enters`: a
/// static ability and no trigger, so nobody can respond to it. The core gives the designation as the permanent arrives
/// (`Entering::becomes_day`), so an entry sent elsewhere gives none, and a game that is day or night already stays what it is.
/// Firmament Sage, Gavony Dawnguard and The Celestus print it.
pub fn becomes_day_as_enters(_: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.becomes_day = true;
    Ok(())
}
