use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "For each player, choose friend or foe. Each friend discards all cards from their hand, then draws that many cards plus
/// one. Khorvath's Fury deals damage to each foe equal to the number of cards in their hand." (CR 101.4, 608.2c): the caster
/// names the friends among all players, themself included, and everyone else is a foe. The friends do theirs first: their
/// hands are discarded together, then each draws in turn order. Then the foes are dealt damage at once, by the hands they
/// have then.
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let everyone: Vec<Target> = g.state().turn_order_from(you).map(Target::Player).collect();
    let chosen = choose::any_number_of_targets(g, you, item.object, everyone, "friends (every other player is a foe)")?;
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let (friends, foes): (Vec<PlayerId>, Vec<PlayerId>) = players.into_iter().partition(|&p| chosen.contains(&Target::Player(p)));
    let hands: Vec<ObjectId> = friends.iter().flat_map(|&p| g.state().zone(Zone::hand(p)).to_vec()).collect();
    let discarded = g.discard_together(&hands);
    g.end_sentence();
    for &friend in &friends {
        let number = discarded.iter().filter(|&&card| g.obj(card).owner == friend).count();
        g.draw(friend, number as u32 + 1);
    }
    g.end_sentence();
    let hits: Vec<(ObjectId, Target, u32)> =
        foes.iter().map(|&foe| (item.object, Target::Player(foe), g.state().zone(Zone::hand(foe)).len() as u32)).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], resolve), ..oracle::KHORVATHS_FURY };
