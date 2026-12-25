use cantrip_api::*;
use cantrip_mechanics::{effects, goad, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(cost("{1}").and(TAP), effects::tap_targets, "{1}, {T}: Tap target artifact.").targets(&[targets::ARTIFACT]),
        ability(cost("{2}").and(TAP), |g, item| effects::surveil(g, item, 1), "{2}, {T}: Surveil 1."),
        ability(cost("{3}").and(TAP), goad::goad_first_target, "{3}, {T}: Goad target creature.").targets(&[targets::CREATURE]),
    ],
    ..oracle::LASER_SCREWDRIVER
};
