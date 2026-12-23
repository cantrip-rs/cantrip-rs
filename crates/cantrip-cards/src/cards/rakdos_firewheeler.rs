use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 2 damage to target opponent and 2 damage to up to one target creature or planeswalker."
/// Both amounts are 2, so one recipe deals 2 to each slot still legal as it resolves (CR 608.2b): a target that is gone is left
/// out, and with no second target chosen only the opponent is dealt.
fn two_damage_to_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        two_damage_to_each_target,
        "When this creature enters, it deals 2 damage to target opponent and 2 damage to up to one target creature or planeswalker.",
    )
    .targets(&[targets::OPPONENT, up_to_one(targets::CREATURE_OR_PLANESWALKER.filter)])],
    ..oracle::RAKDOS_FIREWHEELER
};
