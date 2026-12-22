use cantrip_api::*;
use cantrip_mechanics::triggers::DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY;
use cantrip_mechanics::{choose, day_night, targets};
use cantrip_oracle as oracle;

/// "You may tap or untap target nonland permanent" (`choose::may_tap_or_untap_target`): the target chosen as the trigger goes on
/// the stack, Tap, Untap or Do nothing as it resolves.
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    enters: Some(day_night::becomes_day_as_enters),
    labels: choose::TAP_OR_UNTAP,
    abilities: &[triggered(
        DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY,
        tap_or_untap,
        "Whenever day becomes night or night becomes day, you may tap or untap target nonland permanent.",
    )
    .targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::COMPONENT_COLLECTOR
};
