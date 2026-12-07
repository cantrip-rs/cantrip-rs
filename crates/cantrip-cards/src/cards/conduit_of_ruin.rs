use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, find_to_top};
use cantrip_mechanics::select::{self, up_to};
use cantrip_mechanics::triggers::CAST_THIS_SPELL;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a colorless creature card with mana value 7 or greater?",
    "Reveal it, then shuffle and put that card on top of your library",
    "Search",
    "Don't search",
);

/// "A colorless ... card" (CR 105.2c): a card with no color, as it is in the library.
fn colorless(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).colors.is_empty())
}

const RULE: select::Selection =
    select::Selection::of(up_to(1), &[select::part(&(colorless as SelectFn), 0, ""), select::CREATURE, select::mana_value_at_least(7)]).called("colorless creature");

/// "When you cast this spell, you may search your library for a colorless creature card with mana value 7 or greater, reveal it,
/// then shuffle and put that card on top" (CR 701.23, 701.20): the "may" is asked first, and declining skips the search and the
/// shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    if !ask_may_search(g, player, item.object, &ASK)? {
        return Ok(());
    }
    find_to_top(g, player, item.object, RULE, true)?;
    Ok(())
}

fn creature_spell(chars: &Chars) -> bool {
    chars.is(CardType::Creature)
}

/// "The first creature spell you cast each turn costs {2} less to cast" (CR 601.2f, 118.7): a creature spell cast earlier this turn
/// is the first, whether or not this was on the battlefield for it (the ruling).
fn first_creature_spell_costs_two_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::first_spell_you_cast_each_turn(q, source, player, costed, 2, creature_spell)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CAST_THIS_SPELL,
        search,
        "When you cast this spell, you may search your library for a colorless creature card with mana value 7 or greater, reveal it, then shuffle and put that card on top.",
    )],
    cost_changes: &[first_creature_spell_costs_two_less],
    ..oracle::CONDUIT_OF_RUIN
};
