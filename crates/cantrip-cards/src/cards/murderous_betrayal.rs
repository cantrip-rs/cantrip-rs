use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Pay half your life, rounded up" (CR 107.1a, 118.8, 119.4): the life part of the cost, read off the activating player's life total
/// as the total cost is determined and locked in with it (CR 601.2f by way of 602.2b), so life gained or lost to the mana abilities
/// activated afterwards changes nothing of it. A life total of zero or less has no half to pay.
fn half_your_life(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    let life = q.state().player(asker.controller).life.max(0) as u32;
    CostDelta { life: life.div_ceil(2), ..CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}{B}"),
        effects::destroy_first_target_no_regen,
        "{B}{B}, Pay half your life, rounded up: Destroy target nonblack creature. It can't be regenerated.",
    )
    .targets(&[targets::NONBLACK_CREATURE])
    .cost_change(half_your_life)],
    ..oracle::MURDEROUS_BETRAYAL
};
