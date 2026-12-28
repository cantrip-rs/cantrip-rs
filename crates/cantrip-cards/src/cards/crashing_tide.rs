use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics::you_control_a, targets};
use cantrip_oracle as oracle;

/// "This spell has flash as long as you control a Merfolk" (CR 702.8a): asked as the casting begins, like Bard's Company's
/// Human check; an opponent's Merfolk does not count.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::return_first_target_to_hand_then_draw_a_card),
    flash_if: Some(you_control_a::<{ lands::sub(Subtype::Merfolk) }>),
    ..oracle::CRASHING_TIDE
};
