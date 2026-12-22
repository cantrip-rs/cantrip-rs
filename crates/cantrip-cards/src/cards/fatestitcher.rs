use cantrip_api::*;
use cantrip_mechanics::{choose, targets, unearth};
use cantrip_oracle as oracle;

/// "{T}: You may tap or untap another target permanent." The target is chosen on activation (CR 602.2) and the tap or untap
/// choice is made as the ability resolves (CR 608.2d, 701.26); Hyperion Blacksmith and Pestermite print the same choice.
fn tap_or_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, tap_or_untap, "{T}: You may tap or untap another target permanent.").targets(&[targets::OTHER_PERMANENT]),
        unearth::ability(mana("{U}"), "Unearth {U}"),
    ],
    labels: choose::TAP_OR_UNTAP,
    delayed: &[unearth::EXILE],
    ..oracle::FATESTITCHER
};
