use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::{combat, targets, triggers};
use cantrip_oracle as oracle;

/// "It deals damage equal to its power to the player or planeswalker it's attacking." (CR 508.5, 608.2h): the creature that attacked,
/// though this Equipment has left or moved since (the ruling), with the power it has as this resolves, or last had.
fn it_deals_damage_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = item.subject.object() else { return Ok(()) };
    let power = targets::power_or_last_known(g, attacker).max(0) as u32;
    let attacked = combat::attacked_target(g, attacker);
    combat::damage_the_player_or_planeswalker_attacked(g, attacker, attacked, power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_ATTACKS_SUBJECT,
            it_deals_damage_equal_to_its_power,
            "Whenever equipped creature attacks, it deals damage equal to its power to the player or planeswalker it's attacking.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    ..oracle::MAGE_SLAYER
};
