use cantrip_api::*;
use cantrip_mechanics::{choose, players, select};
use cantrip_oracle as oracle;

/// "Each player chooses a card in their hand. Then each player reveals their chosen card. The owner of each creature card revealed
/// this way with the lowest mana value puts it onto the battlefield." (CR 101.4, 101.4a, 701.20a, 202.3): the choices are made in
/// turn order with the cards face down, then revealed; the creature cards among them that tie for the lowest mana value enter
/// together. A card that isn't chosen or isn't put there stays in its owner's hand.
fn gambit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let turn_order: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &turn_order, |g, player| {
        let hand = g.state().zone(Zone::hand(player)).to_vec();
        let one = select::cards(select::as_many_as_can(1));
        let picked = choose::select(g, player, item.object, Purpose::Choose, hand, one)?;
        chosen.extend(picked.first().map(|&card| (player, card)));
        Ok(())
    })?;
    for &(player, card) in &chosen {
        g.reveal(player, &[card]);
    }
    g.end_sentence();
    chosen.retain(|&(_, card)| g.chars(card).is(CardType::Creature));
    let Some(lowest) = chosen.iter().map(|&(_, card)| g.mana_value(card)).min() else { return Ok(()) };
    let entering: Vec<(ObjectId, PlayerId, bool, PlayerId)> =
        chosen.iter().filter(|&&(_, card)| g.mana_value(card) == lowest).map(|&(owner, card)| (card, owner, false, owner)).collect();
    g.put_all_onto_battlefield_by(&entering, &[])?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], gambit), ..oracle::STRONGHOLD_GAMBIT };
