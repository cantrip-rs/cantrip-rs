//! Forecast (CR 702.57): "Forecast — [Activated ability]" is an activated ability used only from the hand (CR 702.57a), "only
//! during the upkeep step of the card's owner and only once each turn" (CR 702.57b).
//!
//! A card with forecast lists `ability(text, cost, targets, effect)` among its `abilities`, `cost` being what the line prints
//! before "Reveal this card from your hand". The reveal itself is not a part of `cost`: an ability activated from a hand reveals
//! its card as it is activated (CR 602.2a), whatever it costs. `AbilityDef::forecast` says the rest: from the hand, once each
//! turn - of that object, so two copies have a use each and a card that left the hand and came back is a new one (CR 400.7) - and
//! that the card stays revealed "until it leaves the player's hand or until a step or phase that isn't an upkeep step begins"
//! (CR 702.57b), which the core reads from the log.

use cantrip_api::*;

/// The forecast ability. A card in a hand is controlled by its owner, so "the upkeep step of the card's owner" is
/// `your_upkeep`; an additional upkeep step (CR 500.9) is one too, though the turn's one use may be spent by then.
pub const fn ability(
    text: &'static str,
    cost: Cost,
    targets: &'static [TargetSpec],
    effect: fn(&mut dyn Game, &StackItem) -> Result<(), Suspend>,
) -> AbilityDef {
    cantrip_api::ability(cost, effect, text)
        .targets(targets)
        .condition(crate::your_upkeep)
        .forecast()
}
