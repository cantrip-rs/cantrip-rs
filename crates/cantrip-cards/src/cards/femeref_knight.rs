use cantrip_api::*;
use cantrip_mechanics::{effects, flanking};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        flanking::TRIGGER,
        ability(cost("{W}"), |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Vigilance), "{W}: This creature gains vigilance until end of turn."),
    ],
    ..oracle::FEMEREF_KNIGHT
};
