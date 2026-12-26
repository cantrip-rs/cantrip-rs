use cantrip_api::*;
use cantrip_mechanics::{each_of_players_sacrifices, each_player_sacrifices, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

fn any_permanent(_: &dyn Query, _: ObjectId) -> bool {
    true
}

/// "Each opponent sacrifices [`count` permanents] of their choice" (CR 701.21a, 101.4).
fn each_opponent_sacrifices_permanents(g: &mut dyn Game, item: &StackItem, count: u32) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    each_of_players_sacrifices(g, &opponents, item.object, count, any_permanent).map(drop)
}

/// "Roll a d20. 1—9 | Each player sacrifices a permanent of their choice. 10—19 | Each opponent sacrifices a permanent of their choice.
/// 20 | Each opponent sacrifices two permanents of their choice" (CR 706.3).
fn siege_monster(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => each_player_sacrifices(g, item.object, 1, any_permanent).map(drop),
        10..=19 => each_opponent_sacrifices_permanents(g, item, 1),
        20 => each_opponent_sacrifices_permanents(g, item, 2),
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        siege_monster,
        "Siege Monster \u{2014} When this creature enters, roll a d20. 1\u{2014}9 | Each player sacrifices a permanent of their choice. 10\u{2014}19 | Each opponent sacrifices a permanent of their choice. 20 | Each opponent sacrifices two permanents of their choice.",
    )],
    ..oracle::EARTH_CULT_ELEMENTAL
};
