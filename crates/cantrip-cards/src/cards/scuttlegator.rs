use cantrip_api::*;
use cantrip_mechanics::adapt;
use cantrip_oracle as oracle;

/// "As long as this creature has a +1/+1 counter on it, it can attack as though it didn't have defender" (CR 702.3b, 609.4): this
/// creature only, judged as attackers are declared.
fn attacks_despite_defender_with_a_plus_one_counter(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    creature == asker.source && q.state().obj(creature).counters(CounterKind::PlusOne) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{6}{G/U}{G/U}"), adapt::adapt_this::<3>, "{6}{G/U}{G/U}: Adapt 3.")],
    attacks_despite_defender: &[attacks_despite_defender_with_a_plus_one_counter],
    ..oracle::SCUTTLEGATOR
};
