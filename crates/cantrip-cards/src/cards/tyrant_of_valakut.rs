use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, surge, targets};
use cantrip_oracle as oracle;

/// "If its surge cost was paid" (CR 702.117a): the Dragon was cast for its surge cost, as it entered.
fn its_surge_cost_was_paid(q: &dyn Query, asker: &Asker) -> bool {
    surge::surged(q, asker.source)
}

/// "When this creature enters, if its surge cost was paid, it deals 3 damage to any target" (CR 603.6a, 603.4, 120.3): the
/// target is chosen as the trigger goes on the stack and may be any target; the intervening "if" is checked as it triggers
/// and again as it resolves.
pub static CARD: CardDef = CardDef {
    ways: &[surge::way(mana("{3}{R}{R}"), "Surge {3}{R}{R}")],
    abilities: &[triggered(THIS_ENTERS, effects::damage_first_target::<3>, "When this creature enters, if its surge cost was paid, it deals 3 damage to any target.")
        .targets(&[targets::ANY])
        .condition(its_surge_cost_was_paid)],
    ..oracle::TYRANT_OF_VALAKUT
};
