use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{choose, cloak, effects, select};
use cantrip_oracle as oracle;

/// "Cloak a card from your hand" (CR 701.58a): its controller chooses a card in their hand as the mode resolves and puts it onto the
/// battlefield face down as a 2/2 creature with ward {2}, one they control. With an empty hand there is nothing to choose or cloak.
fn cloak_a_card_from_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let chosen = choose::select(g, player, item.object, Purpose::Choose, hand, select::cards(select::exactly(1)))?;
    cloak::cloak(g, player, &chosen, false)?;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(cloak_a_card_from_your_hand, "Cloak a card from your hand."),
    mode(effects::plus_one_counter_on_each_colorless_creature_you_control, "Put a +1/+1 counter on each colorless creature you control."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        BEGINNING_OF_YOUR_COMBAT,
        &MODAL,
        "At the beginning of combat on your turn, choose one \u{2014} Cloak a card from your hand; or put a +1/+1 counter on each colorless creature you control.",
    )],
    ..oracle::VANNIFAR_EVOLVED_ENIGMA
};
