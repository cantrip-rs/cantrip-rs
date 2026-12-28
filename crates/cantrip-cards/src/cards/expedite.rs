use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gains haste until end of turn. Draw a card." (CR 611.2a, 121.1)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::first_target_gains_until_end_of_turn_then_draw_a_card::<{ Keywords::of(&[Keyword::Haste]).0 }>),
    ..oracle::EXPEDITE
};
