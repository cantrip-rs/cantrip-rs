use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 4 damage to you." The creature is the source; the damage goes to the controller of the
/// trigger (CR 120.3, 113.7a), so it still deals the damage when the creature has left the battlefield.
fn four_damage_to_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, Target::Player(item.controller), 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, four_damage_to_you, "When this creature enters, it deals 4 damage to you.")],
    ..oracle::LAVA_HOUNDS
};
