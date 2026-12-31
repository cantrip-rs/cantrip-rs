use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "As long as this creature has three or more +1/+1 counters on it, it can attack as though it didn't have defender"
/// (CR 702.3b, 609.4, 122.1): only this creature, and asked again each time attacks are declared, so it follows the counters.
fn attacks_with_three_or_more_plus_one_counters(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    creature == asker.source && q.state().obj(creature).counters(CounterKind::PlusOne) >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SURVEILLED, triggers::you_surveil),
        effects::plus_one_counter_on_this,
        "Whenever you surveil, put a +1/+1 counter on this creature.",
    )],
    attacks_despite_defender: &[attacks_with_three_or_more_plus_one_counters],
    ..oracle::THOUGHTBOUND_PHANTASM
};
