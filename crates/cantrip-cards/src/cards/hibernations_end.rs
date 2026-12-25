use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, library};
use cantrip_oracle as oracle;

const SEARCH: Question = Question::new(
    "SearchLibrary",
    "search your library for a creature card with mana value equal to the number of age counters on {source}?",
    "Put it onto the battlefield, then shuffle",
    "Search",
    "Don't search",
);

/// "Whenever you pay this enchantment's cumulative upkeep" (CR 702.24a, 603.2).
fn you_pay_its_cumulative_upkeep(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CumulativeUpkeep { permanent, player, paid: true, .. } if *permanent == me.source && *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "You may search your library for a creature card with mana value equal to the number of age counters on this enchantment" (CR 701.23a),
/// counted as this resolves, as it last existed if it has left (CR 608.2h).
fn may_find_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &SEARCH)? {
        library::search_for_a_creature_of_its_counters_to_battlefield::<{ CounterKind::Age as usize }>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(when_asked(EventMask::CUMULATIVE_UPKEEP, you_pay_its_cumulative_upkeep), may_find_a_creature, "Whenever you pay this enchantment's cumulative upkeep, you may search your library for a creature card with mana value equal to the number of age counters on this enchantment, put it onto the battlefield, then shuffle."),
    ],
    ..oracle::HIBERNATIONS_END
};
