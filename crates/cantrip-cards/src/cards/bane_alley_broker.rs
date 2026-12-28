use cantrip_api::*;
use cantrip_mechanics::{choose, hand, select};
use cantrip_oracle as oracle;

/// "Return a card exiled with this creature to its owner's hand" (CR 607.2a, 400.3): the ability's controller chooses which.
fn return_a_card_exiled_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exiled_with(g.linked(item));
    let chosen = choose::select(g, item.controller, item.object, Purpose::ReturnToHand, exiled, select::cards(select::as_many_as_can(1)))?;
    g.return_to_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, hand::draw_then_exile_a_card_face_down_with_this, "{T}: Draw a card, then exile a card from your hand face down."),
        ability(
            cost("{U}{B}, {T}"),
            return_a_card_exiled_with_this,
            "{U}{B}, {T}: Return a card exiled with this creature to its owner's hand.",
        ),
    ],
    ..oracle::BANE_ALLEY_BROKER
};
