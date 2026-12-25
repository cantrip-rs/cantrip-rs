use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "You may tap or untap target creature" (CR 701.26): the target is judged as the ability resolves, and its controller
/// chooses Tap, Untap or Do nothing (CR 608.2d).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}").and(TAP), effect, "{U}, {T}: You may tap or untap target creature.")
        .targets(&[targets::CREATURE])],
    labels: choose::TAP_OR_UNTAP,
    ..oracle::NIBLIS_OF_THE_BREATH
};
