use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{statics, sunburst};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        statics::plus_one_plus_one_per_charge_counter_on_this,
        "Equipped creature gets +X/+X, where X is the number of charge counters on this Equipment.",
    )],
    ..oracle::OPALINE_BRACERS
};
