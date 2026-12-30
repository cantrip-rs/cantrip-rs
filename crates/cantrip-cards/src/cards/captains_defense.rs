use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

// "Target blocking creature gets +2/+2 until end of turn. Draw a card." (CR 611.2a, 121.1): the pump and the draw are two
// instructions, done in that order; the pump is on the target and the draw is the controller's.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::BLOCKING_CREATURE], effects::target_creature_gets_then_draw_a_card::<2, 2>),
    ..oracle::CAPTAINS_DEFENSE
};
