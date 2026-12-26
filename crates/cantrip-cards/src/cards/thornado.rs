use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Destroy target creature with flying. (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{1}{G}"), "Cycling {1}{G} ({1}{G}, Discard this card: Draw a card.)")],
    spell: spell(&[targets::CREATURE_WITH_FLYING], effects::destroy_first_target),
    ..oracle::THORNADO
};
