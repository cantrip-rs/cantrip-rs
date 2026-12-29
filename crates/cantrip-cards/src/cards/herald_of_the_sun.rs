use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Another target creature with flying" (CR 115.1, 702.9): a creature with flying as the layers give it now, other than this
/// Herald, which has flying itself.
fn another_creature_with_flying(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if id != asker.source && targets::has_flying_creature(q, id))
}

const TARGET: TargetSpec = target(another_creature_with_flying);

/// "{3}{W}: Put a +1/+1 counter on another target creature with flying." (CR 602.2, 122.1, 115.1): an activated ability whose target is
/// chosen when it is put on the stack; the counter goes on it as it resolves, by `effects::plus_one_counter_on_target`.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{W}"), effects::plus_one_counter_on_target, "{3}{W}: Put a +1/+1 counter on another target creature with flying.")
        .targets(&[TARGET])],
    ..oracle::HERALD_OF_THE_SUN
};
