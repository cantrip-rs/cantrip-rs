use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, support, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature with a counter on it" (CR 115.1, 122.1): any kind of counter; asked as the ability is activated and as it
/// resolves (CR 608.2b).
fn creature_with_a_counter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.obj(id).has_counters())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        support::enters_support::<2>("When this enchantment enters, support 2."),
        ability(
            cost("{1}"),
            delayed::this_turn_watching_target_0,
            "{1}: Choose target creature with a counter on it. When that creature dies this turn, return that card to its owner's hand.",
        )
        .targets(&[target(creature_with_a_counter)]),
    ],
    delayed: &[triggered(triggers::THIS_DIES, effects::return_what_it_became_to_hand, "When that creature dies this turn, return that card to its owner's hand.")],
    ..oracle::TOGETHER_FOREVER
};
