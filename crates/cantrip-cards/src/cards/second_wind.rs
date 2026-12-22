use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{T}"), attach::tap_enchanted, "{T}: Tap enchanted creature."),
        ability(cost("{T}"), attach::untap_enchanted, "{T}: Untap enchanted creature."),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::SECOND_WIND
};
