use cantrip_api::*;
use cantrip_mechanics::{mana, tokens};
use cantrip_oracle as oracle;

/// Enters tapped; taps for {R} or {W}; {4}, {T}: investigate (CR 701.16a).
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Red, Color::White]), "{T}: Add {R} or {W}."),
        ability(
            cost("{4}, {T}"),
            |g, item| tokens::investigate(g, item.controller),
            "{4}, {T}: Investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")",
        ),
    ],
    ..oracle::HALL
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
