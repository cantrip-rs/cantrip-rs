use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(TAP), effects::tap_targets, "{W}, {T}: Tap target creature.").targets(&[targets::CREATURE]),
        ability(cost("{B}").and(TAP), effects::target_player_loses_life::<1>, "{B}, {T}: Target player loses 1 life.").targets(&[targets::PLAYER]),
    ],
    ..oracle::STORMSCAPE_APPRENTICE
};
