use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "Exile all nontoken permanents. Starting with you, each player chooses one of the exiled cards and puts it onto the
/// battlefield tapped under their control. Repeat this process until all cards exiled this way have been chosen." (CR 406.2,
/// 101.4, 110.2a): the exile is one event; then each player in turn order takes one at a time. A card that can't be put onto the
/// battlefield can't be chosen (the ruling; CR 304.4, 303.4g) and stays in exile, though it may be chosen later once it can be.
fn auction(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.obj(id).token).collect();
    let exiled: Vec<ObjectId> = g.exile_all(&permanents).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    g.end_sentence();
    let players: Vec<PlayerId> = g.state().turn_order_from(item.controller).collect();
    loop {
        let mut chose = false;
        for &player in &players {
            let cards: Vec<ObjectId> =
                exiled.iter().copied().filter(|&card| g.obj(card).became.is_none() && g.could_enter(card, player)).collect();
            if let Some(&card) = choose::select(g, player, item.object, Purpose::PutOntoBattlefield, cards, select::cards(select::exactly(1)))?.first() {
                g.put_onto_battlefield_by(card, player, true, player)?;
                g.end_sentence();
                chose = true;
            }
        }
        if !chose {
            return Ok(());
        }
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[], auction), ..oracle::THIEVES_AUCTION };
