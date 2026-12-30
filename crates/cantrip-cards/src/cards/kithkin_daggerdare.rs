use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(TAP),
        effects::target_creature_gets::<2, 2>,
        "{G}, {T}: Target attacking creature gets +2/+2 until end of turn.",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::KITHKIN_DAGGERDARE
};
