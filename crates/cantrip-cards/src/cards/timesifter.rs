use cantrip_api::*;
use cantrip_mechanics::{top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Each player exiles the top card of their library. The player who exiled the card with the greatest mana value takes an extra turn after this
/// one. If two or more players' cards are tied for greatest, the tied players repeat this process until the tie is broken" (CR 101.4, 202.3,
/// 500.7): each time the cards leave together, and a player who exiled none is out. With every tied library empty nobody takes a turn.
fn greatest_mana_value_takes_an_extra_turn(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let mut players: Vec<PlayerId> = g.state().apnap().collect();
    loop {
        let tops: Vec<ObjectId> = players.iter().flat_map(|&p| top_of_library(g, p, 1)).collect();
        let exiled: Vec<ObjectId> = g.exile_all(&tops).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Exile)).collect();
        let Some(greatest) = exiled.iter().map(|&c| g.mana_value(c)).max() else { return Ok(()) };
        players = exiled.into_iter().filter(|&c| g.mana_value(c) == greatest).map(|c| g.obj(c).owner).collect();
        if let [player] = players[..] {
            g.add_extra_turns(player, 1);
            return Ok(());
        }
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_UPKEEP,
        greatest_mana_value_takes_an_extra_turn,
        "At the beginning of each upkeep, each player exiles the top card of their library. The player who exiled the card with the greatest mana value takes an extra turn after this one. If two or more players' cards are tied for greatest, the tied players repeat this process until the tie is broken.",
    )],
    ..oracle::TIMESIFTER
};
