use cantrip_api::*;
use cantrip_mechanics::attach::{attached_creature_is_human, attached_object, equip};
use cantrip_mechanics::statics::{have_first_strike, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_first_strike, "Equipped creature has first strike."),
        static_ability(
            Layer::PtModify,
            attached_creature_is_human,
            plus_pt::<1, 1>,
            "As long as equipped creature is a Human, it gets +1/+1.",
        ),
    ],
    ..oracle::SHARPENED_PITCHFORK
};
