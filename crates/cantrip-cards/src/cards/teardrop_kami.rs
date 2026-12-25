use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "You may tap or untap target creature" (CR 701.26): the target is judged as the ability resolves, and its controller
/// chooses Tap, Untap or Do nothing (CR 608.2d). The Kami is already gone (sacrificed as a cost), so it does not matter
/// whether it is still on the battlefield.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effect, "Sacrifice this creature: You may tap or untap target creature.")
        .targets(&[targets::CREATURE])],
    labels: choose::TAP_OR_UNTAP,
    ..oracle::TEARDROP_KAMI
};
