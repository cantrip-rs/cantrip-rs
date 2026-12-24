use cantrip_api::*;
use cantrip_mechanics::{afterlife, effects, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &["Flying"],
    abilities: &[
        ability(cost("{W}"), |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Vigilance), "{W}: This creature gains vigilance until end of turn."),
        ability(cost("{B}"), effects::this_gains_deathtouch, "{B}: This creature gains deathtouch until end of turn."),
        afterlife::trigger::<2>("Afterlife 2 (When this creature dies, create two 1/1 white and black Spirit creature tokens with flying.)"),
    ],
    ..oracle::SERAPH_OF_THE_SCALES
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];
