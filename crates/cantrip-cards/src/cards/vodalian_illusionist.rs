use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}{U}").and(TAP),
        effects::target_creature_phases_out,
        "{U}{U}, {T}: Target creature phases out.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::VODALIAN_ILLUSIONIST
};
