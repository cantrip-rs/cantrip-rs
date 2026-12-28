use cantrip_api::*;
use cantrip_mechanics::{double, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}{U}, {T}"),
        double::each_kind_of_counter_on_each_target,
        "{G}{U}, {T}: Double the number of each kind of counter on target artifact, creature, or land.",
    )
    .targets(&[targets::ARTIFACT_CREATURE_OR_LAND])],
    ..oracle::VOREL_OF_THE_HULL_CLADE
};
