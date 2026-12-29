use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const FOR_EACH_OPPONENT: TargetSpec =
    targets::UP_TO_ONE_CREATURE_CARD_IN_EACH_OPPONENTS_GRAVEYARD.labelled("Creature card in {player}'s graveyard");

/// "You may put up to one target creature card from that player's graveyard onto the battlefield under your control" (CR
/// 601.2c, 608.2b, 110.2a): of the targets still legal, you may put any number of them, and they enter all at once (the ruling).
fn put_them_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let legal = targets::legal_objects(g, item);
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, legal, select::cards(select::ANY_NUMBER))?;
    let entering: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        put_them_onto_the_battlefield,
        "When this creature enters, for each opponent, you may put up to one target creature card from that player's graveyard onto the battlefield under your control.",
    )
    .targets(&[FOR_EACH_OPPONENT])],
    ..oracle::SEPULCHRAL_PRIMORDIAL
};
