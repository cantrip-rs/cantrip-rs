use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, discard a card. Target creature gets -5/-5 until end of turn." (CR 118.8, 701.9a,
/// 611.2a): the discard is paid as the spell is cast; the -5/-5 is the one effect.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-5, -5>),
    additional_cost: Some(discard_cards(1)),
    ..oracle::WASTE_AWAY
};
