use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}").and(TAP), effects::target_creature_phases_out, "{2}, {T}: Target creature you control phases out.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::HAYSTACK
};
