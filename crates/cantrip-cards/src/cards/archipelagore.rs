use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets};
use cantrip_oracle as oracle;

/// "X, where X is the number of times this creature has mutated" (CR 603.3d, 702.140d): counted as the targets are chosen.
fn times_mutated_as_count(q: &dyn Query, asker: &Asker) -> u32 {
    mutate::times_mutated(q, asker.source)
}

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{5}{U}"), "Mutate {5}{U}")],
    abilities: &[triggered(mutate::THIS_MUTATES, effects::tap_and_keep_tapped, "Whenever this creature mutates, tap up to X target creatures, where X is the number of times this creature has mutated. Those creatures don't untap during their controller's next untap step.")
        .targets(&[targets::CREATURE.between(0, TargetSpec::COUNTED)])
        .counted_by(times_mutated_as_count)],
    ..oracle::ARCHIPELAGORE
};
