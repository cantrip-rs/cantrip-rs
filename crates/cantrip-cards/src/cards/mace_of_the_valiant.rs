use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{have_vigilance, plus_one_plus_one_per_charge_counter_on_this};
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_ENTERS;
use cantrip_oracle as oracle;

/// "Whenever a creature you control enters, put a charge counter on this Equipment" (CR 603.2, 122.1). The equipped creature
/// gets +1/+1 for each charge counter here and has vigilance (CR 613.4c, 613.1f).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            CREATURE_YOU_CONTROL_ENTERS,
            effects::charge_counters_on_self::<1>,
            "Whenever a creature you control enters, put a charge counter on this Equipment.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(
            Layer::Ability,
            attached_object,
            have_vigilance,
            "Equipped creature gets +1/+1 for each charge counter on this Equipment and has vigilance.",
        ),
        static_ability(
            Layer::PtModify,
            attached_object,
            plus_one_plus_one_per_charge_counter_on_this,
            "Equipped creature gets +1/+1 for each charge counter on this Equipment and has vigilance.",
        )
        .continues(),
    ],
    ..oracle::MACE_OF_THE_VALIANT
};
