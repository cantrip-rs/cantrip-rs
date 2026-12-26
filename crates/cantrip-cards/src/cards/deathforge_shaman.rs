use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{R}")),
    abilities: &[triggered(THIS_ENTERS, damage_twice_per_kick, "When this creature enters, it deals damage to target player or planeswalker equal to twice the number of times it was kicked.")
        .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::DEATHFORGE_SHAMAN
};

/// "Deals damage equal to twice the number of times it was kicked" (CR 702.33d): zero kicks deal no damage.
fn damage_twice_per_kick(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = 2 * g.obj(item.object).kicked;
    damage_target(g, item, 0, amount);
    Ok(())
}
