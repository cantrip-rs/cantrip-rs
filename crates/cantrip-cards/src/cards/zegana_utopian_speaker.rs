use cantrip_api::*;
use cantrip_mechanics::{adapt, effects, statics, triggers};
use cantrip_oracle as oracle;

/// "If you control another creature with a +1/+1 counter on it" (CR 603.4): asked as Zegana enters and again as the ability
/// resolves.
fn you_control_another_creature_with_a_plus_one_counter(q: &dyn Query, asker: &Asker) -> bool {
    effects::creatures_you_control_with_plus_one_counters(q, asker.controller).into_iter().any(|id| id != asker.source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| effects::draw(g, item, 1),
            "When Zegana enters, if you control another creature with a +1/+1 counter on it, draw a card.",
        )
        .condition(you_control_another_creature_with_a_plus_one_counter),
        ability(cost("{4}{G}{U}"), adapt::adapt_this::<4>, "{4}{G}{U}: Adapt 4."),
    ],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_with_plus_one_counters,
        statics::have_trample,
        "Each creature you control with a +1/+1 counter on it has trample.",
    )],
    ..oracle::ZEGANA_UTOPIAN_SPEAKER
};
