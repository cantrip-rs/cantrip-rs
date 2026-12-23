use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 3 damage to target opponent or planeswalker and 3 damage to up to one target creature."
/// Both amounts are 3, so one recipe deals 3 to each slot still legal as it resolves (CR 608.2b): a target that is gone is left
/// out, and with no creature chosen only the opponent or planeswalker is dealt.
fn three_damage_to_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        three_damage_to_each_target,
        "When this creature enters, it deals 3 damage to target opponent or planeswalker and 3 damage to up to one target creature.",
    )
    .targets(&[targets::OPPONENT_OR_PLANESWALKER, up_to_one(targets::CREATURE.filter)])],
    ..oracle::BURNING_SUNS_AVATAR
};
