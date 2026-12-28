use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}, {T}"),
        |g, item| tokens::investigate(g, item.controller),
        "{3}, {T}: Investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")",
    )],
    ..oracle::FLOODHOUND
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
