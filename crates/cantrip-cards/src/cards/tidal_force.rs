use cantrip_api::*;
use cantrip_mechanics::triggers::EACH_UPKEEP;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "At the beginning of each upkeep, you may tap or untap target permanent." (CR 503.1): every player's upkeep, the target chosen as
/// the trigger goes on the stack. As it resolves its controller chooses Tap, Untap or Do nothing (CR 608.2d, 701.26); nothing if the
/// target is gone (CR 608.2b).
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[triggered(EACH_UPKEEP, tap_or_untap, "At the beginning of each upkeep, you may tap or untap target permanent.")
        .targets(&[targets::PERMANENT])],
    ..oracle::TIDAL_FORCE
};
