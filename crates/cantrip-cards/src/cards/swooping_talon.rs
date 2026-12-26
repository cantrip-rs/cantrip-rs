use cantrip_api::*;
use cantrip_mechanics::{effects, provoke};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}"),
            effects::this_loses_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying]).0 }>,
            "{1}: This creature loses flying until end of turn.",
        ),
        provoke::TRIGGER,
    ],
    ..oracle::SWOOPING_TALON
};
