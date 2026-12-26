use cantrip_api::*;
use cantrip_mechanics::{effects, flanking};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        flanking::TRIGGER,
        ability(
            cost("{1}{R}"),
            |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Menace),
            "{1}{R}: This creature gains menace until end of turn. (It can't be blocked except by two or more creatures.)",
        ),
    ],
    ..oracle::SEARING_SPEAR_ASKARI
};
