use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "a creature source": the types of the source a copied ability may come from.
const CREATURE_SOURCE: u16 = TypeSet::of(&[CardType::Creature]).0;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}"),
        copy::copy_target_ability,
        "{1}, {T}: Copy target activated or triggered ability you control from a creature source. You may choose new targets for the copy.",
    )
    .targets(&[target(targets::your_ability_from_a_source_of_types::<CREATURE_SOURCE>)])],
    ..oracle::ECHO_PERCEPTIVE_PRODIGY
};
