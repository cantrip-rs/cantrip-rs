use cantrip_api::*;
use cantrip_mechanics::attach::{attached_creature_is_human, attached_object, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

/// "As long as equipped creature is a Human, it gets an additional +1/+0" (CR 613.4c, layer 7c): a second bonus from the same
/// Equipment, which applies only while the creature is a Human as the layers so far leave it.
pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0."),
        static_ability(
            Layer::PtModify,
            attached_creature_is_human,
            plus_pt::<1, 0>,
            "As long as equipped creature is a Human, it gets an additional +1/+0.",
        ),
    ],
    ..oracle::SILVER_INLAID_DAGGER
};
