use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

/// "{W}{B}, {T}, Sacrifice another creature: Put a +1/+1 counter on each creature you control" (CR 118.3, 122.1a): the creature
/// sacrificed is another one, not Aron; the counters go on the creatures its controller controls when it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}{B}, {T}").and(Cost::sacrifice(1, filters::another_creature)),
        effects::plus_one_counter_on_each_creature_you_control,
        "{W}{B}, {T}, Sacrifice another creature: Put a +1/+1 counter on each creature you control.",
    )],
    ..oracle::ARON_BENALIAS_RUIN
};
