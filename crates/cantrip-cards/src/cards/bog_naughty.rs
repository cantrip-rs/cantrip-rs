use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(Cost::sacrifice(1, targets::filters::food)),
        effects::target_creature_gets::<-3, -3>,
        "{2}{B}, Sacrifice a Food: Target creature gets -3/-3 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::BOG_NAUGHTY
};
