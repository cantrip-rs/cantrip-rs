use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}").and(sacrifice(1, filters::another_creature)),
        effects::gain_life_equal_sacrificed_creatures_toughness,
        "{1}{G}, Sacrifice another creature: You gain life equal to the sacrificed creature's toughness.",
    )],
    ..oracle::KHERU_DREADMAW
};
