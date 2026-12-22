use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(3, targets::filters::another_creature),
        hand::may_put_a_creature_card_onto_battlefield,
        "Sacrifice three other creatures: You may put a creature card from your hand onto the battlefield. Activate only as a sorcery and only once each turn.",
    )
    .sorcery_speed()
    .once_each_turn()],
    ..oracle::AKUL_THE_UNREPENTANT
};
