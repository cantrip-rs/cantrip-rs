use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::token_you_control_enters),
            |g, item| effects::draw(g, item, 1),
            "Master Tactician \u{2014} Whenever one or more tokens you control enter, draw a card.",
        )
        .once_per_batch(),
        ability(
            cost("{6}"),
            tokens::create_astartes_warriors::<2>,
            "Chapter Master \u{2014} {6}: Create two 2/2 white Astartes Warrior creature tokens with vigilance.",
        ),
    ],
    ..oracle::MARNEUS_CALGAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ASTARTES_WARRIOR];
