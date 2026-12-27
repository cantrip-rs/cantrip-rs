use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{choose, effects, targets};
use cantrip_oracle as oracle;

/// "You may tap or untap target artifact or creature" (CR 701.26, 608.2d): the target is chosen as the ability goes on the stack,
/// and as it resolves its controller chooses Tap, Untap or Do nothing (`choose::may_tap_or_untap_target`).
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    labels: choose::TAP_OR_UNTAP,
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        ability(TAP.and(Cost::pay_energy(2)), tap_or_untap, "{T}, Pay {E}{E}: You may tap or untap target artifact or creature.")
            .targets(&[targets::ARTIFACT_OR_CREATURE]),
    ],
    ..oracle::JANJEET_SENTRY
};
