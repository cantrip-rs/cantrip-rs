use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, it deals 2 damage to each opponent and you gain 2 life." One damage event per opponent
/// still in the game (CR 120.2), then the controller gains 2 life (CR 119.3). The death trigger is a leaves-the-
/// battlefield trigger that looks back at the creature (CR 603.10a).
fn drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_and_gain_life(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, drain, "When this creature dies, it deals 2 damage to each opponent and you gain 2 life.")],
    ..oracle::SERRATED_SCORPION
};
