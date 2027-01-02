use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::plus_one_plus_one_per_charge_counter_on_this;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Whenever equipped creature deals combat damage (CR 510.2, 603.2c): one charge counter, once for all of that combat damage.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE, effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>, "Whenever equipped creature deals combat damage, put a charge counter on this Equipment."),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_one_plus_one_per_charge_counter_on_this, "Equipped creature gets +1/+1 for each charge counter on this Equipment."),
    ],
    ..oracle::BANSHEES_BLADE
};
