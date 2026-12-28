use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_target;
use cantrip_mechanics::statics::{grant_delayed_ability, your_creatures};
use cantrip_mechanics::triggers::ward;
use cantrip_mechanics::{history, targets};
use cantrip_oracle as oracle;

const WARD: &str = "Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)";

/// "Each creature you control with a counter on it" (CR 122.1): a counter of any kind (ruling 2024-03-08).
fn your_creatures_with_a_counter(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && q.state().obj(affected).has_counters()
}

/// "Target creature that entered this turn" (CR 603.6a): a creature on the battlefield whose zone change onto it is in
/// this turn's history, whoever controls it.
fn creature_that_entered_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if history::entered_this_turn(q.history(), id))
}

/// Ward (CR 702.21) is given to each creature by one static ability in layer 6 (CR 613.1f), an ability of its own for each
/// Acolyte (CR 113.2c).
pub static CARD: CardDef = CardDef {
    delayed: &[ward::<1>(WARD)],
    statics: &[static_ability(Layer::Ability, your_creatures_with_a_counter, grant_delayed_ability, "Each creature you control with a counter on it has ward {1}.")],
    abilities: &[ability(TAP, plus_one_counter_on_target, "{T}: Put a +1/+1 counter on target creature that entered this turn.")
        .targets(&[target(creature_that_entered_this_turn)])],
    ..oracle::CATHEDRAL_ACOLYTE
};
