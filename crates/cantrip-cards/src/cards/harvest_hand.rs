use cantrip_api::*;
use cantrip_mechanics::{attach::{attached_creature_is_human, attached_object, equip}, effects, statics, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 1>, "Equipped creature gets +1/+1."),
        static_ability(
            Layer::Ability,
            attached_creature_is_human,
            statics::have_menace,
            "As long as equipped creature is a Human, it has menace. (It can't be blocked except by two or more creatures.)",
        ),
    ],
    ..oracle::SCROUNGED_SCYTHE
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::return_it_transformed_under_your_control,
        "When this creature dies, return it to the battlefield transformed under your control.",
    )],
    back: Some(&BACK),
    ..oracle::HARVEST_HAND
};
