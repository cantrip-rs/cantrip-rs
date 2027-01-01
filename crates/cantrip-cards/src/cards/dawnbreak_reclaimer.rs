use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, triggers};
use cantrip_oracle as oracle;

const RETURN_THEM: Question =
    Question::new("ReturnToBattlefield", "return those cards to the battlefield?", "Each under its owner's control", "Return them", "Leave them");

/// "Choose a creature card in an opponent's graveyard, then that player chooses a creature card in your graveyard. You may return
/// those cards to the battlefield under their owners' control." Nothing is targeted. While any opponent has a creature card
/// there, one of those is chosen; when none has, you choose the opponent who chooses from yours, and that card may still come
/// back (the ruling). Both return together, or the one of them that can enter; where neither can, nothing is offered (CR 608.2d).
fn reclaim(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let one = || select::creature_cards(select::as_many_as_can(1));
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let theirs: Vec<ObjectId> = opponents.iter().flat_map(|&p| g.state().graveyard_cards(p)).collect();
    let mut cards = choose::select(g, you, item.object, Purpose::Choose, theirs, one())?;
    let that_player = match cards.first() {
        Some(&card) => Some(g.obj(card).owner),
        None => choose::an_opponent(g, you, item.object, "chooses a creature card in your graveyard", 0)?,
    };
    if let Some(opponent) = that_player {
        let yours = g.state().graveyard_cards(you).collect();
        cards.extend(choose::select(g, opponent, item.object, Purpose::Choose, yours, one())?);
    }
    g.end_sentence();
    let returning: Vec<(ObjectId, PlayerId)> = cards.iter().map(|&card| (card, g.obj(card).owner)).collect();
    if effects::ask_may_enter(g, you, item.object, &returning, Purpose::Ask(&RETURN_THEM))? {
        g.put_all_onto_battlefield(&returning)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        reclaim,
        "At the beginning of your end step, choose a creature card in an opponent's graveyard, then that player chooses a creature card in your graveyard. You may return those cards to the battlefield under their owners' control.",
    )],
    ..oracle::DAWNBREAK_RECLAIMER
};
