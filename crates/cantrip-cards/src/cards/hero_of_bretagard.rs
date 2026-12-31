use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

const ANGEL_TEXT: &str = "As long as this creature has five or more counters on it, it has flying and is an Angel in addition to its other types.";
const GOD_TEXT: &str = "As long as this creature has ten or more counters on it, it has indestructible and is a God in addition to its other types.";

/// "As long as this creature has `N` or more counters on it" (CR 122.1, 604.1): counters of every kind, added up.
fn itself_with_counters<const N: i32>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().obj(source).counters_in_all() >= N
}

/// Each "as long as" ability is one effect in layers 4 and 6 (CR 613.1d, 613.1f), the second part continuing the first (CR 613.6).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, triggers::cards_from_your_hand_or_permanents_by_you_exiled),
        effects::that_many_plus_one_counters_on_this,
        "Whenever one or more cards are put into exile from your hand or a spell or ability you control exiles one or more permanents from the battlefield, put that many +1/+1 counters on this creature.",
    )
    .once_per_batch()],
    statics: &[
        static_ability(Layer::Type, itself_with_counters::<5>, statics::also_a::<{ lands::sub(Subtype::Angel) }>, ANGEL_TEXT),
        static_ability(Layer::Ability, itself_with_counters::<5>, statics::have_flying, ANGEL_TEXT).continues(),
        static_ability(Layer::Type, itself_with_counters::<10>, statics::also_a::<{ lands::sub(Subtype::God) }>, GOD_TEXT),
        static_ability(Layer::Ability, itself_with_counters::<10>, statics::have_indestructible, GOD_TEXT).continues(),
    ],
    ..oracle::HERO_OF_BRETAGARD
};
