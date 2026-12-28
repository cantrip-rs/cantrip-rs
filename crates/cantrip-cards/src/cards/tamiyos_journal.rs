use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{library, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            |g, item| tokens::investigate(g, item.controller),
            "At the beginning of your upkeep, investigate. (To investigate, create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")",
        ),
        ability(
            cost("{T}").and(sacrifice(3, filters::clue)),
            library::search_for_a_card_to_hand,
            "{T}, Sacrifice three Clues: Search your library for a card, put that card into your hand, then shuffle.",
        ),
    ],
    ..oracle::TAMIYOS_JOURNAL
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
