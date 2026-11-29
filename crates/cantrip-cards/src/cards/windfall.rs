use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each player discards their hand, then draws cards equal to the greatest number of cards a player discarded this way."
/// Every hand goes at once (CR 701.9a, 101.4), nobody choosing; what each player discarded is the cards that left their
/// hand by it, wherever a replacement put them (madness, CR 702.35a), and a card a replacement kept in a hand is not
/// counted. Then each player draws that many, the active player first (CR 121.2c).
fn each_player_discards_then_draws_the_greatest(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let hands: Vec<ObjectId> = players.iter().flat_map(|&p| g.state().zone(Zone::hand(p)).to_vec()).collect();
    let discarded = g.discard_together(&hands);
    let greatest = players.iter().map(|&p| discarded.iter().filter(|&&card| g.obj(card).owner == p).count() as u32).max().unwrap_or_default();
    for &p in &players {
        g.draw(p, greatest);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_player_discards_then_draws_the_greatest), ..oracle::WINDFALL };
