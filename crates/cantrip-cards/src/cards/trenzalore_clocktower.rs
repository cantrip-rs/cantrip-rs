use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, shuffle_hands_and_graveyards_in};
use cantrip_oracle as oracle;

/// "Add {U}. Put a time counter on Trenzalore Clocktower." (CR 605.1a, 122.1): the counter is part of the mana ability.
fn add_blue_and_a_time_counter(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::U, 1);
    g.add_counters(asker.source, CounterKind::Time, 1);
    Ok(())
}

/// "Activate only if you control a Time Lord" (CR 602.5b): any permanent with the creature type, a word (CR 612.2).
fn you_control_a_time_lord(q: &dyn Query, asker: &Asker) -> bool {
    permanents_with_subtype_you_control(q, asker.controller, q.words(asker.source).subtype(Subtype::TimeLord)) > 0
}

/// "Shuffle your graveyard and hand into your library, then draw seven cards." (CR 701.24, 121.1, 608.2c)
fn regenerate_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    shuffle_hands_and_graveyards_in(g, &[item.controller]);
    g.end_sentence();
    g.draw(item.controller, 7);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::U).by(add_blue_and_a_time_counter), "{T}: Add {U}. Put a time counter on Trenzalore Clocktower."),
        ability(
            cost("{1}{U}").and(TAP).and(remove_counters(CounterKind::Time, 12)).and(EXILE_THIS),
            regenerate_your_hand,
            "{1}{U}, {T}, Remove twelve time counters from Trenzalore Clocktower and exile it: Shuffle your graveyard and hand into your library, then draw seven cards. Activate only if you control a Time Lord.",
        )
        .condition(you_control_a_time_lord),
    ],
    ..oracle::TRENZALORE_CLOCKTOWER
};
