use cantrip_api::*;
use cantrip_mechanics::{choose, players, select};
use cantrip_oracle as oracle;

/// "Mill three cards. Then starting with the next opponent in turn order, each opponent chooses a creature card in your
/// graveyard that hasn't been chosen. Return each card chosen this way to the battlefield under your control" (CR 701.17a,
/// 101.4, 608.2d): the choices are made in turn order from the controller, each opponent told what the ones before chose,
/// and a creature card already chosen is no longer a candidate. An opponent with no creature card to choose from chooses
/// nothing, and the cards chosen come back together once every opponent has chosen.
fn mill_three_then_opponents_return_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, 3);
    let opponents: Vec<PlayerId> = g.state().turn_order_from(item.controller).filter(|&p| p != item.controller).collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &opponents, |g, who| {
        let candidates: Vec<ObjectId> = {
            let q: &dyn Query = g;
            q.state().graveyard_cards(item.controller).filter(|&card| q.chars(card).is(CardType::Creature) && !chosen.contains(&card)).collect()
        };
        if candidates.is_empty() {
            return Ok(());
        }
        chosen.extend(choose::select_whether_or_not_it_can_enter(g, who, item.object, Purpose::PutOntoBattlefield, candidates, select::cards(select::exactly(1)))?);
        Ok(())
    })?;
    let placed: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, item.controller)).collect();
    g.put_all_onto_battlefield(&placed)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], mill_three_then_opponents_return_creatures),
    ..oracle::REJOIN_THE_FIGHT
};
