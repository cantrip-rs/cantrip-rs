use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}{B}"),
        effects::destroy_first_target_no_regen,
        "{B}{B}, Pay half your life, rounded up: Destroy target nonblack creature. It can't be regenerated.",
    )
    .targets(&[targets::NONBLACK_CREATURE])
    .cost_change(cost_reduction::half_your_life)],
    ..oracle::MURDEROUS_BETRAYAL
};
