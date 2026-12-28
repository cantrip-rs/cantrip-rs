use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose any target. Scry 3, then reveal the top card of your library. Riddle of Lightning deals damage equal to that card's
/// mana value to that permanent or player."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::scry_then_damage_first_target_by_top_mana_value::<3>),
    ..oracle::RIDDLE_OF_LIGHTNING
};
