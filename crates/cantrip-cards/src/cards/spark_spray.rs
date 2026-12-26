use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Spark Spray deals 1 damage to any target. (CR 120.3, 608.2b)
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{R}"), "Cycling {R} ({R}, Discard this card: Draw a card.)")],
    spell: spell(&[targets::ANY], effects::damage_first_target::<1>),
    ..oracle::SPARK_SPRAY
};
