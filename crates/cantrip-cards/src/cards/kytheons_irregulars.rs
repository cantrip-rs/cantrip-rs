use cantrip_api::*;
use cantrip_mechanics::{effects, renown, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        renown::renown::<1>("Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)"),
        ability(cost("{W}{W}"), effects::tap_targets, "{W}{W}: Tap target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::KYTHEONS_IRREGULARS
};
