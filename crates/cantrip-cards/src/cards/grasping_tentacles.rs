use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Target opponent mills eight cards. You may put an artifact card from that player's graveyard onto the battlefield under your
/// control." (CR 701.17a, 608.2c, 110.2a): the opponent mills eight, then the artifact card you choose is taken from that
/// graveyard as it now is, and enters under your control.
fn opponent_mills_eight_you_may_put_an_artifact_from_their_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    g.mill(opponent, 8);
    g.end_sentence();
    let graveyard = g.state().graveyard_cards(opponent).collect();
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, graveyard, select::artifact_cards(select::up_to(1)))?;
    let cards: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], opponent_mills_eight_you_may_put_an_artifact_from_their_graveyard),
    ..oracle::GRASPING_TENTACLES
};
