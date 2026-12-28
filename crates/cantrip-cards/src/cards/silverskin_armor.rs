use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{artifact_too, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[
        static_ability(Layer::Type, attached_object, artifact_too, "Equipped creature gets +1/+1 and is an artifact in addition to its other types."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1 and is an artifact in addition to its other types.")
            .continues(),
    ],
    ..oracle::SILVERSKIN_ARMOR
};
