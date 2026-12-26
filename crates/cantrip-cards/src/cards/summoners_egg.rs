use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, triggers};
use cantrip_oracle as oracle;

/// "You may exile a card from your hand face down" (CR 406.3, 607.2a): any one card, or none, linked to this creature.
fn may_exile_a_card_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let chosen = choose::select(g, item.controller, item.object, Purpose::Exile, hand, select::cards(select::up_to(1)))?;
    g.exile_face_down(&chosen, Some(g.linked(item)));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_exile_a_card_face_down,
            "Imprint \u{2014} When this creature enters, you may exile a card from your hand face down.",
        ),
        triggered(
            triggers::THIS_DIES,
            effects::turn_exiled_card_up_creature_onto_battlefield,
            "When this creature dies, turn the exiled card face up. If it's a creature card, put it onto the battlefield under your control.",
        ),
    ],
    ..oracle::SUMMONERS_EGG
};
