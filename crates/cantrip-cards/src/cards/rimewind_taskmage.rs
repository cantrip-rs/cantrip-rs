use cantrip_api::*;
use cantrip_mechanics::{choose, snow, targets};
use cantrip_oracle as oracle;

/// "{1}, {T}: You may tap or untap target permanent." The target is chosen as the ability is activated, and as it resolves its
/// controller chooses Tap, Untap or Do nothing (`choose::may_tap_or_untap_target`, CR 608.2d, 701.26); nothing if it is gone.
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[
        ability(cost("{1}, {T}"), tap_or_untap, "{1}, {T}: You may tap or untap target permanent. Activate only if you control four or more snow permanents.")
            .targets(&[targets::PERMANENT])
            .condition(snow::four_or_more_snow_permanents),
    ],
    ..oracle::RIMEWIND_TASKMAGE
};
