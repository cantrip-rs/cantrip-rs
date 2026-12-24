use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "He deals 1 damage to each opponent and you gain 1 life" (CR 120.3, 119.3): each opponent is dealt 1 and its controller gains 1.
fn ping_each_opponent_and_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_and_gain_life(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        ping_each_opponent_and_gain_life,
        "Whenever Boomerang attacks, he deals 1 damage to each opponent and you gain 1 life.",
    )],
    ..oracle::BOOMERANG_BLADE_FLINGER
};
