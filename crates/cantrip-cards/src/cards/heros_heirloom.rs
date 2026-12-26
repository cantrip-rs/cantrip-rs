use cantrip_api::*;
use cantrip_mechanics::attach::{attached_creature_is_legendary, attached_object, equip};
use cantrip_mechanics::statics::{have_trample_and_haste, plus_pt};
use cantrip_oracle as oracle;

/// "As long as equipped creature is legendary, it has trample and haste" (CR 613.1f, layer 6): the legendary supertype is read as the
/// creature has it in the layers so far, so a creature that gains or loses legendary by another effect is judged by that.
pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Equipped creature gets +2/+1."),
        static_ability(
            Layer::Ability,
            attached_creature_is_legendary,
            have_trample_and_haste,
            "As long as equipped creature is legendary, it has trample and haste.",
        ),
    ],
    ..oracle::HEROS_HEIRLOOM
};
