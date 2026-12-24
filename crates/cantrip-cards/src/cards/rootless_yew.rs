use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// "With power or toughness 6 or greater" (CR 208.1, 208.2): the card chosen has either stat, each read as it is, at 6 or more.
/// A card with no power (or no toughness) is judged by the other stat alone.
fn power_or_toughness_six_or_greater(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        chars.power.is_some_and(|power| i64::from(power) >= 6) || chars.toughness.is_some_and(|toughness| i64::from(toughness) >= 6)
    })
}

/// "When this creature dies, search your library for a creature card with power or toughness 6 or greater, reveal it, put it
/// into your hand, then shuffle": the search may find none (CR 701.23b), so the card is `up_to(1)`.
fn search_for_a_big_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::creature_cards(select::up_to(1)).with(part(&(power_or_toughness_six_or_greater as SelectFn), 0, ""));
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        search_for_a_big_creature,
        "When this creature dies, search your library for a creature card with power or toughness 6 or greater, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::ROOTLESS_YEW
};
