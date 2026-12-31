use cantrip_api::*;
use cantrip_mechanics::{attach, statics};
use cantrip_oracle as oracle;

/// "This ability costs {X} less to activate, where X is the power of the creature it targets." The announced target sets the
/// equip cost (CR 601.2f, 602.2b); only generic mana is reduced (CR 118.7a), and a creature with no positive power takes nothing off.
fn less_per_power_of_target(q: &dyn Query, _: &Asker, _: Costed, targets: &[Target]) -> CostDelta {
    let power: u32 = targets
        .iter()
        .filter_map(|t| t.object())
        .map(|creature| q.chars(creature).power.unwrap_or(0).max(0) as u32)
        .sum();
    CostDelta::less(power)
}

pub static CARD: CardDef = CardDef {
    abilities: &[attach::equip(mana("{10}"), "Equip {10}. This ability costs {X} less to activate, where X is the power of the creature it targets.")
        .cost_change(less_per_power_of_target)],
    // The base power and toughness are set in layer 7b (CR 613.4b), so any +X/+X still applies on top.
    statics: &[static_ability(
        Layer::PtSet,
        attach::attached_object,
        statics::base_pt::<10, 10>,
        "Equipped creature has base power and toughness 10/10.",
    )],
    ..oracle::BELT_OF_GIANT_STRENGTH
};
