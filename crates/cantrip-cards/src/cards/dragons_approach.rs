use cantrip_api::*;
use cantrip_mechanics::{effects, lands, library};
use cantrip_oracle as oracle;

const EXILE_AND_SEARCH: Question = Question::new(
    "Exile",
    "exile this spell and four cards named Dragon's Approach from your graveyard?",
    "If you do, search your library for a Dragon creature card, put it onto the battlefield, then shuffle",
    "Exile them",
    "Don't exile",
)
.no_default();

/// "Dragon's Approach deals 3 damage to each opponent. You may exile this spell and four cards named Dragon's Approach from your
/// graveyard. If you do, search your library for a Dragon creature card, put it onto the battlefield, then shuffle." The exile
/// and search are `may_exile_this_and_four_namesakes_to_search_for_a_creature`.
///
/// "A deck can have any number of cards named Dragon's Approach" is a deck-construction rule, read by the deck rules from the
/// text, and no line of code here.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent(g, item, 3);
    g.end_sentence();
    library::may_exile_this_and_four_namesakes_to_search_for_a_creature(
        g,
        item,
        &CARD,
        lands::sub(Subtype::Dragon),
        "Dragon creature",
        "a Dragon",
        &EXILE_AND_SEARCH,
    )
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::DRAGONS_APPROACH };
