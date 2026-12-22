use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 2 damage to each opponent and you gain 2 life": the life is gained whether or not the
/// damage was dealt (CR 608.2c).
fn drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_and_gain_life(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(THIS_ENTERS, drain, "When this creature enters, it deals 2 damage to each opponent and you gain 2 life."),
    ],
    ..oracle::GRASPING_THRULL
};
