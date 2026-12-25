use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::library::{self, object_names};
use cantrip_mechanics::select::{self, Part, Selection};
use cantrip_mechanics::{history, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a card named The Underworld Cookbook?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "A card named The Underworld Cookbook" (CR 201.2a).
fn named_the_underworld_cookbook(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| object_names(q, card).contains(&"The Underworld Cookbook"))
}

const THE_UNDERWORLD_COOKBOOK: Part = part(&(named_the_underworld_cookbook as SelectFn), 0, "");

const FOUND: Selection = Selection::of(select::up_to(1), &[THE_UNDERWORLD_COOKBOOK]).called("card named The Underworld Cookbook");

fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &ASK)? {
        library::find_to_hand(g, item.controller, item.object, FOUND, true)?;
    }
    Ok(())
}

/// "Target creature deals 6 damage to itself": the creature is the source of the damage (CR 120.3, 609.7).
fn burn_itself(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.damage(creature, Target::Object(creature), 6);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "As long as you've discarded a card this turn, you may pay {B/R} to cast this spell."
    // It has no mana cost, so only this or another alternative cost casts it (CR 118.6, 118.6a).
    ways: &[way(cost("{B/R}"), ZoneKind::Hand, "Pay {B/R}").condition(|q, asker| history::cards_discarded_this_turn(q, asker.controller) > 0)],
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search,
            "When Asmoranomardicadaistinaculdacar enters, you may search your library for a card named The Underworld Cookbook, reveal it, put it into your hand, then shuffle.",
        ),
        ability(Cost::sacrifice(2, targets::filters::food), burn_itself, "Sacrifice two Foods: Target creature deals 6 damage to itself.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::ASMORANOMARDICADAISTINACULDACAR
};
