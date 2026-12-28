use cantrip_api::*;
use cantrip_mechanics::{library, pump, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an Ally creature card?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

const ALLY_CARD: Selection = Selection::of(select::up_to(1), &[select::CREATURE, select::subtype_card(Subtype::Ally)]).called("Ally creature");

/// "When General Tazri enters, you may search your library for an Ally creature card, reveal it, put it into your hand, then
/// shuffle" (CR 701.23).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, ALLY_CARD)
}

/// "Ally creatures you control get +X/+X until end of turn, where X is the number of colors among those creatures" (CR 611.2c,
/// 105.1). The Allies are those the controller has as the ability resolves, and X is judged then: colorless is no color, and
/// an Ally of another player does not count. "Ally" is a word of this card's text (CR 612.2).
fn allies_get_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ally = g.words(item.object).subtype(Subtype::Ally);
    let allies: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).has_subtype(ally))
        .collect();
    let colors = allies.iter().fold(ColorSet::NONE, |set, &id| ColorSet(set.0 | g.chars(id).colors.0));
    let x = colors.iter().count() as i32;
    instruction(g, |g| {
        for &ally in &allies {
            pump(g, item.object, ally, x, x);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search,
            "When General Tazri enters, you may search your library for an Ally creature card, reveal it, put it into your hand, then shuffle.",
        ),
        ability(
            cost("{W}{U}{B}{R}{G}"),
            allies_get_x,
            "{W}{U}{B}{R}{G}: Ally creatures you control get +X/+X until end of turn, where X is the number of colors among those creatures.",
        ),
    ],
    ..oracle::GENERAL_TAZRI
};
