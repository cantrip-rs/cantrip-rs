use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "You may exile a creature card from your graveyard. If you do, return target artifact or enchantment card from your
/// graveyard to your hand." The target was chosen as the trigger went on the stack (CR 603.3d). The creature card is chosen
/// as the ability resolves, and choosing none is not doing it (CR 608.2d). The return happens only if the target is still a
/// legal target then (CR 608.2b): an artifact creature card that was exiled, being the target itself, is a new object in
/// exile, so nothing returns (the 2021-02-05 ruling).
fn exile_then_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Exile, graveyard, select::CREATURE_CARD)?;
    let Some(&creature) = chosen.first() else { return Ok(()) };
    g.exile_all(&[creature]);
    effects::return_first_target_to_hand(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, exile_then_return, "When this creature enters, you may exile a creature card from your graveyard. If you do, return target artifact or enchantment card from your graveyard to your hand.")
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::MASTER_SKALD
};
