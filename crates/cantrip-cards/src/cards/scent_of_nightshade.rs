use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| hand::reveal_any_number_of_color_and_target_creature_gets(g, item, Color::Black, -1)),
    ..oracle::SCENT_OF_NIGHTSHADE
};
