use cantrip_api::*;
use cantrip_mechanics::statics::{other_enchantment_creatures_you_control, plus_pt};
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "an enchantment source": the types of the source a copied ability may come from.
const ENCHANTMENT_SOURCE: u16 = TypeSet::of(&[CardType::Enchantment]).0;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, other_enchantment_creatures_you_control, plus_pt::<1, 1>, "Other enchantment creatures you control get +1/+1.")],
    abilities: &[ability(
        cost("{G}, {T}"),
        copy::copy_target_ability,
        "{G}, {T}: Copy target activated or triggered ability you control from an enchantment source. You may choose new targets for the copy.",
    )
    .targets(&[target(targets::your_ability_from_a_source_of_types::<ENCHANTMENT_SOURCE>)])],
    ..oracle::WEAVER_OF_HARMONY
};
