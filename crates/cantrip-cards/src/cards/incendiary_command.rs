use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Incendiary Command deals 2 damage to each creature." (CR 120.3)
fn two_to_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 2);
    Ok(())
}

/// "Each player discards all the cards in their hand, then draws that many cards." (CR 701.9a, 101.4, 121.2c): every hand goes at
/// once, then each player, the active player first, draws as many as left their own hand.
fn everyone_wheels(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let hands: Vec<ObjectId> = players.iter().flat_map(|&p| g.state().zone(Zone::hand(p)).to_vec()).collect();
    let discarded = g.discard_together(&hands);
    let counts: Vec<(PlayerId, u32)> = players.iter().map(|&p| (p, discarded.iter().filter(|&&card| g.obj(card).owner == p).count() as u32)).collect();
    for (player, count) in counts {
        g.draw(player, count);
    }
    Ok(())
}

/// "Choose two" (CR 700.2): the modes are carried out in the order printed (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::damage_first_target::<4>, "Incendiary Command deals 4 damage to target player or planeswalker.")
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    mode(two_to_each_creature, "Incendiary Command deals 2 damage to each creature."),
    mode(effects::destroy_first_target, "Destroy target nonbasic land.").targets(&[targets::NONBASIC_LAND]),
    mode(everyone_wheels, "Each player discards all the cards in their hand, then draws that many cards."),
])
.choose(2, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::INCENDIARY_COMMAND };
