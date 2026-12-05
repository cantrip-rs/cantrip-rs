//! Boast (CR 702.142a): "[Cost]: [Effect]. Activate only if this creature attacked this turn and only once each turn."
//! Broadside Bombardiers prints it.
//!
//! A card with boast lists `ability(text, cost, targets, effect)` among its `abilities`. It is a boast ability
//! (`ActivatedDef::boast`, CR 702.142b), which a card can name: "Creatures you control can boast twice during each of your
//! turns rather than once" is an `ActivationAllowance` of `LimitedAbilities::Boast` (Birgi, God of Storytelling).

use cantrip_api::*;

fn attacked_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.attacked_this_turn(asker.source)
}

/// The boast ability: activated only if its source attacked this turn, and, by `boast`, once each turn.
pub const fn ability(
    text: &'static str,
    cost: Cost,
    targets: &'static [TargetSpec],
    effect: fn(&mut dyn Game, &StackItem) -> Result<(), Suspend>,
) -> AbilityDef {
    cantrip_api::ability(cost, effect, text)
        .targets(targets)
        .condition(attacked_this_turn)
        .boast()
}
