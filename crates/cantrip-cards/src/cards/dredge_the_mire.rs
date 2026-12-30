use cantrip_api::*;
use cantrip_mechanics::{choose, players, select};
use cantrip_oracle as oracle;

/// "Each opponent chooses a creature card in their graveyard. Put those cards onto the battlefield under your control." (CR
/// 101.4): chosen in turn order, each opponent knowing the choices before theirs, and then put there together.
fn dredge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(you).any(|o| o == p)).collect();
    let mut chosen: Vec<(ObjectId, PlayerId)> = Vec::new();
    players::each_in_turn(g, &opponents, |g, opponent| {
        let graveyard = g.state().graveyard_cards(opponent).collect();
        let one = select::creature_cards(select::as_many_as_can(1));
        chosen.extend(choose::select(g, opponent, item.object, Purpose::Choose, graveyard, one)?.into_iter().map(|card| (card, you)));
        Ok(())
    })?;
    g.end_sentence();
    g.put_all_onto_battlefield(&chosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], dredge), ..oracle::DREDGE_THE_MIRE };
