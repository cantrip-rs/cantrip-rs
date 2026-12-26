use cantrip_api::*;
use cantrip_mechanics::attach::{attached_creature_is_human, attached_object, equip};
use cantrip_mechanics::statics::{have_lifelink, plus_pt};
use cantrip_oracle as oracle;

/// "As long as equipped creature is a Human, it has lifelink" (CR 613.1f, layer 6): the Human subtype is read as the creature has it in
/// the layers before this one, which apply in order (CR 613.1).
pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<3, 0>, "Equipped creature gets +3/+0."),
        static_ability(
            Layer::Ability,
            attached_creature_is_human,
            have_lifelink,
            "As long as equipped creature is a Human, it has lifelink.",
        ),
    ],
    ..oracle::BUTCHERS_CLEAVER
};
