use cantrip_api::*;
use cantrip_mechanics::{afterlife, targets, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}").and(sacrifice(1, targets::filters::another_nontoken_creature)),
            tokens::create_a_white_and_black_spirit,
            "{3}, Sacrifice another nontoken creature: Create a 1/1 white and black Spirit creature token with flying.",
        ),
        afterlife::trigger::<3>("Afterlife 3 (When this creature dies, create three 1/1 white and black Spirit creature tokens with flying.)"),
    ],
    ..oracle::KNIGHT_OF_THE_LAST_BREATH
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];
