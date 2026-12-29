use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering::of_subtype, targets};
use cantrip_oracle as oracle;

/// "{1}{G}, Sacrifice a Human: Put two +1/+1 counters on target creature" (CR 602.2, 122.1a): any Human permanent you control may be
/// sacrificed, this creature too (CR 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}").and(sacrifice(1, of_subtype::<{ lands::sub(Subtype::Human) }>)),
        effects::two_plus_one_counters_on_target,
        "{1}{G}, Sacrifice a Human: Put two +1/+1 counters on target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::DERANGED_OUTCAST
};
