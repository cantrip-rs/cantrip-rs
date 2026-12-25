use cantrip_api::*;
use cantrip_mechanics::{choose, library, targets};
use cantrip_oracle as oracle;

/// "Exile up to five target creature cards from graveyards. An opponent separates those cards into two piles. Put all cards from
/// the pile of your choice onto the battlefield under your control and the rest into their owners' graveyards." (CR 700.3, 608.2c-d):
/// the cards still in graveyards are exiled together, an opponent of the controller's choice separates those that reached exile,
/// without being targeted (the ruling), and the controller takes a pile, either of which may be empty (CR 700.3d). The pile
/// enters at once (CR 101.4), then the rest are put into graveyards at once.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards = targets::legal_objects(g, item);
    let exiled = g.exile_all(&cards);
    let exiled = library::still_exiled(g, &exiled);
    let (chosen, rest) = choose::an_opponent_separates_you_choose(g, item, exiled)?;
    let entering: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&entering)?;
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_A_GRAVEYARD.between(0, 5)], effect),
    ..oracle::BONEYARD_PARLEY
};
