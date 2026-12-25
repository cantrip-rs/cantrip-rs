use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

/// "Draw a card, then exile a card from your hand face down" (CR 406.3, 607.2a): the card is exiled with this creature, whose
/// controller may look at it. An empty hand exiles nothing.
fn draw_then_exile_a_card_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::draw(g, item, 1)?;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::Exile, hand, select::cards(select::as_many_as_can(1)))?;
    let exiled = g.exile_face_down(&chosen, Some(g.linked(item)));
    g.controller_may_look(&exiled);
    Ok(())
}

/// "Return a card exiled with this creature to its owner's hand" (CR 607.2a, 400.3): the ability's controller chooses which.
fn return_a_card_exiled_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exiled_with(g.linked(item));
    let chosen = choose::select(g, item.controller, item.object, Purpose::ReturnToHand, exiled, select::cards(select::as_many_as_can(1)))?;
    g.return_to_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, draw_then_exile_a_card_face_down, "{T}: Draw a card, then exile a card from your hand face down."),
        ability(
            cost("{U}{B}, {T}"),
            return_a_card_exiled_with_this,
            "{U}{B}, {T}: Return a card exiled with this creature to its owner's hand.",
        ),
    ],
    ..oracle::BANE_ALLEY_BROKER
};
