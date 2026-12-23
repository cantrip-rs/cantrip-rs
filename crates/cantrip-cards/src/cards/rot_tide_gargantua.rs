use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices, exploit};
use cantrip_oracle as oracle;

/// "When this creature exploits a creature, each opponent sacrifices a creature of their choice." (CR 701.21a, 101.4)
fn each_opponent_sacrifices_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            each_opponent_sacrifices_a_creature,
            "When this creature exploits a creature, each opponent sacrifices a creature of their choice.",
        ),
    ],
    ..oracle::ROT_TIDE_GARGANTUA
};
