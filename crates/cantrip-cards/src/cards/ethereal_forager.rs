use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

/// "You may return an instant or sorcery card exiled with this creature to its owner's hand" (CR 607.2q, 608.2d): the cards its delve
/// exiled, found also when the creature has left the battlefield (CR 113.7a, the ruling). Declining chooses none.
fn may_return_a_delved_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exiled_with(g.linked(item));
    let rule = select::instant_or_sorcery_cards(select::up_to(1));
    let chosen = choose::select(g, item.controller, item.object, Purpose::ReturnToHand, exiled, rule)?;
    g.return_to_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_return_a_delved_card,
        "Whenever this creature attacks, you may return an instant or sorcery card exiled with this creature to its owner's hand.",
    )],
    ..oracle::ETHEREAL_FORAGER
};
