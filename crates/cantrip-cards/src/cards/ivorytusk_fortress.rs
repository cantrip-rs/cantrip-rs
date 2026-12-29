use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Each creature you control with a +1/+1 counter on it" (CR 502.3, 611.3a): asked as each other player's untap step untaps, of the
/// creature as it is then.
fn creature_you_control_with_a_plus_one_counter(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    statics::creature_you_control(q, asker, creature) && q.state().obj(creature).counters(CounterKind::PlusOne) > 0
}

pub static CARD: CardDef = CardDef {
    untap_in_others_untap_steps: &[creature_you_control_with_a_plus_one_counter],
    ..oracle::IVORYTUSK_FORTRESS
};
