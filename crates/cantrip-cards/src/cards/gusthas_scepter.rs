use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

/// "Exile a card from your hand face down. You may look at it for as long as it remains exiled." (CR 406.3, 607.2a): the card
/// is exiled with this artifact, and the player who activated may look at it, whoever controls the artifact later.
fn exile_a_card_from_your_hand_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::Exile, hand, select::cards(select::as_many_as_can(1)))?;
    let exiled = g.exile_face_down(&chosen, Some(g.linked(item)));
    g.look_at(you, &exiled);
    Ok(())
}

/// "Return a card you own exiled with this artifact to your hand." (CR 607.2a): a card another player owns stays.
fn return_a_card_you_own(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let yours: Vec<ObjectId> = g.exiled_with(g.linked(item)).into_iter().filter(|&card| g.obj(card).owner == item.controller).collect();
    let chosen = choose::select(g, item.controller, item.object, Purpose::ReturnToHand, yours, select::cards(select::as_many_as_can(1)))?;
    g.return_to_hand(&chosen);
    Ok(())
}

/// "Put all cards exiled with this artifact into their owner's graveyard." (CR 603.10d, 607.2a).
fn put_exiled_cards_into_graveyards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    g.put_into_graveyard(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, exile_a_card_from_your_hand_face_down, "{T}: Exile a card from your hand face down. You may look at it for as long as it remains exiled."),
        ability(TAP, return_a_card_you_own, "{T}: Return a card you own exiled with this artifact to your hand."),
        triggered(
            triggers::YOU_LOSE_CONTROL_OF_THIS,
            put_exiled_cards_into_graveyards,
            "When you lose control of this artifact, put all cards exiled with this artifact into their owner's graveyard.",
        ),
    ],
    ..oracle::GUSTHAS_SCEPTER
};
