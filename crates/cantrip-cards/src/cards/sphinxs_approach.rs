use cantrip_api::*;
use cantrip_mechanics::{lands, library};
use cantrip_oracle as oracle;

const EXILE_AND_SEARCH: Question = Question::new(
    "Exile",
    "exile this spell and four cards named Sphinx's Approach from your graveyard?",
    "If you do, search your library for a Sphinx creature card, put it onto the battlefield, then shuffle",
    "Exile them",
    "Don't exile",
)
.no_default();

/// "Draw two cards. Then you may exile this spell and four cards named Sphinx's Approach from your graveyard. If you do,
/// search your library for a Sphinx creature card, put it onto the battlefield, then shuffle."
///
/// The draw is two cards (CR 121.2); the rest is `may_exile_this_and_four_namesakes_to_search_for_a_creature`.
///
/// "A deck can have any number of cards named Sphinx's Approach" is a deck-construction rule, not an ability: it is not
/// in any game and no line of code here.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    g.end_sentence();
    library::may_exile_this_and_four_namesakes_to_search_for_a_creature(
        g,
        item,
        &CARD,
        lands::sub(Subtype::Sphinx),
        "Sphinx creature",
        "a Sphinx",
        &EXILE_AND_SEARCH,
    )
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SPHINXS_APPROACH };
