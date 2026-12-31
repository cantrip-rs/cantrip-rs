use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip_cost};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::plus_one_plus_one_per_charge_counter_on_this;
use cantrip_oracle as oracle;

/// "This Equipment enters with X charge counters on it." (CR 107.3m, 614.1c); "Equipped creature gets +1/+1 for each charge
/// counter on this Equipment." (CR 613.4c); "Equip\u{2014}Remove a charge counter from this Equipment." (CR 702.6a): the counter
/// is the cost, so the bonus shrinks as the ability is activated (the ruling) and there is nothing to pay it with without one.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::Charge as usize }>),
    abilities: &[equip_cost(remove_counters(CounterKind::Charge, 1), "Equip\u{2014}Remove a charge counter from this Equipment.")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_plus_one_per_charge_counter_on_this,
        "Equipped creature gets +1/+1 for each charge counter on this Equipment.",
    )],
    ..oracle::SIGIL_OF_DISTINCTION
};
