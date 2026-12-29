use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_artifact_landwalk, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_artifact_landwalk, "Equipped creature gets +2/+0 and has artifact landwalk."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0 and has artifact landwalk.").continues(),
    ],
    ..oracle::VECTIS_GLOVES
};
