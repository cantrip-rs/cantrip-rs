use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

const STATIC_TEXT: &str = "As long as Ezio has two or more counters on it, it has first strike and is an Assassin in addition to its other types.";

/// "As long as Ezio has two or more counters on it" (CR 122.1, 604.1): counters of every kind, added up.
fn itself_with_two_or_more_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().obj(source).counters_in_all() >= 2
}

/// The Assassin subtype is a layer 4 effect and first strike a layer 6 one (CR 613.1d, 613.1f): one ability, so the second
/// continues the first (CR 613.6).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, effects::plus_one_counter_on_this, "Whenever Ezio attacks, put a +1/+1 counter on it.")],
    statics: &[
        static_ability(Layer::Type, itself_with_two_or_more_counters, statics::also_a::<{ lands::sub(Subtype::Assassin) }>, STATIC_TEXT),
        static_ability(Layer::Ability, itself_with_two_or_more_counters, statics::have_first_strike, STATIC_TEXT).continues(),
    ],
    ..oracle::EZIO_BRASH_NOVICE
};
