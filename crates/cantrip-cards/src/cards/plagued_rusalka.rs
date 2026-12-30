use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(Cost::sacrifice(1, targets::filters::creature)),
        effects::target_creature_gets::<-1, -1>,
        "{B}, Sacrifice a creature: Target creature gets -1/-1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::PLAGUED_RUSALKA
};
