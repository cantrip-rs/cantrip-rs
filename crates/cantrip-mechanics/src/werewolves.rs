//! The Werewolves' two upkeep abilities (Innistrad and Shadows over Innistrad blocks): the Human face transforms after a turn with no
//! spells, the Werewolf face after a turn in which one player cast two. Kessig Forgemaster, Huntmaster of the Fells and Daybreak Ranger
//! print them.

use cantrip_api::*;

use crate::{effects, history, triggers};

/// "If no spells were cast last turn" (CR 603.4): asked as the ability triggers and again as it resolves.
fn no_spells_last_turn(q: &dyn Query, _: &Asker) -> bool {
    history::casts_last_turn(q).next().is_none()
}

/// "If a player cast two or more spells last turn" (CR 603.4): one player cast at least two; two players casting one each do
/// not count (the rulings).
fn a_player_cast_two_last_turn(q: &dyn Query, _: &Asker) -> bool {
    q.state().seats().any(|p| history::casts_last_turn(q).filter(|c| c.player == p).nth(1).is_some())
}

/// "At the beginning of each upkeep, if no spells were cast last turn, transform [this]." with the name the card gives itself.
pub const fn transforms_after_no_spells(text: &'static str) -> AbilityDef {
    triggered(triggers::EACH_UPKEEP, effects::transform_self, text).condition(no_spells_last_turn)
}

/// "At the beginning of each upkeep, if a player cast two or more spells last turn, transform [this]." with the name the card gives
/// itself.
pub const fn transforms_after_two_spells(text: &'static str) -> AbilityDef {
    triggered(triggers::EACH_UPKEEP, effects::transform_self, text).condition(a_player_cast_two_last_turn)
}

pub const TRANSFORM_AFTER_NO_SPELLS: AbilityDef =
    transforms_after_no_spells("At the beginning of each upkeep, if no spells were cast last turn, transform this creature.");
pub const TRANSFORM_AFTER_TWO_SPELLS: AbilityDef =
    transforms_after_two_spells("At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.");
