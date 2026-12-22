use cantrip_api::*;
use cantrip_mechanics::{exert, hand};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        hand::may_put_a_creature_card_onto_battlefield,
        "You may exert this creature as it attacks. When you do, you may put a creature card from your hand onto the battlefield.",
    )],
    ..oracle::CHAMPION_OF_RHONAS
};
