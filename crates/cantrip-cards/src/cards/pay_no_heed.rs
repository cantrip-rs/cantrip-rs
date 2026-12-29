use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Prevent all damage a source of your choice would deal this turn" (CR 615.1, 609.7a): the chosen source is asked on
/// resolution, and the effect is about that source for the rest of the turn.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevention::all_damage_from_chosen_source_this_turn),
    granted_preventions: &[prevention::FROM_CHOSEN_SOURCE.text("Prevent all damage a source of your choice would deal this turn.")],
    ..oracle::PAY_NO_HEED
};
