use cantrip_api::*;
use cantrip_mechanics::{targets::power_or_last_known, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// The players being attacked (CR 508.1b): by any attacking creature, each counted once. One attacking a planeswalker or a battle
/// attacks no player.
fn players_being_attacked(q: &dyn Query) -> u32 {
    q.state().apnap().filter(|&player| q.state().attackers.iter().any(|a| a.target == Target::Player(player))).count() as u32
}

/// "Roll a d20 for each player being attacked and ignore all but the highest roll. 1—9 | This creature deals damage equal to its power
/// to you. 10—19 | to defending player. 20 | to each opponent." (CR 706.6, 508.5, 608.2h): with no player being attacked no die is
/// rolled, so there is no result. Its power is read as the damage is dealt.
fn roll_for_each_player_attacked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (you, mastiff) = (item.controller, item.object);
    let dice = players_being_attacked(g);
    if dice == 0 {
        return Ok(());
    }
    let hit: Vec<PlayerId> = match g.roll_and_keep_highest(you, 20, dice, 0).result {
        1..=9 => vec![you],
        10..=19 => g.defending_player(mastiff).into_iter().collect(),
        20 => g.state().opponents(you).collect(),
        _ => Vec::new(),
    };
    let power = power_or_last_known(g, mastiff).max(0) as u32;
    let damage: Vec<(ObjectId, Target, u32)> = hit.into_iter().map(|player| (mastiff, Target::Player(player), power)).collect();
    g.damage_together(&damage);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        roll_for_each_player_attacked,
        "Whenever this creature attacks, roll a d20 for each player being attacked and ignore all but the highest roll.\n1\u{2014}9 | This creature deals damage equal to its power to you.\n10\u{2014}19 | This creature deals damage equal to its power to defending player.\n20 | This creature deals damage equal to its power to each opponent.",
    )],
    ..oracle::IRON_MASTIFF
};
