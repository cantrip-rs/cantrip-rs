use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Each player discards all the cards in their hand, then creates that many 2/2 black Zombie creature tokens." (CR 701.9a,
/// 101.4, 111.1): every hand goes at once; "that many" is what that player discarded, wherever the cards went, and all the
/// tokens are then made together, each player's under their own control.
fn discard_hands_then_make_zombies(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let hands: Vec<ObjectId> = players.iter().flat_map(|&p| g.state().zone(Zone::hand(p)).to_vec()).collect();
    let discarded = g.discard_together(&hands);
    g.end_sentence();
    let zombie = g.card_id(&tokens::ZOMBIE);
    let zombies: Vec<(CardId, PlayerId)> = players
        .iter()
        .flat_map(|&p| {
            let count = discarded.iter().filter(|&&card| g.obj(card).owner == p).count();
            std::iter::repeat_n((zombie, p), count)
        })
        .collect();
    g.create_tokens_together(&zombies)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], discard_hands_then_make_zombies), ..oracle::AWAKEN_THE_ERSTWHILE };

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
