use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(sacrifice(1, targets::filters::another_creature)),
        effects::two_plus_one_counters_on_this,
        "{1}{B}, Sacrifice another creature: Put two +1/+1 counters on this creature. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::VORACIOUS_NULL
};
