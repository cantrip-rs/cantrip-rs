use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(TAP),
        effects::tap_targets,
        "Stunning Strike \u{2014} {1}{W}, {T}: Tap target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::HALF_ELF_MONK
};
