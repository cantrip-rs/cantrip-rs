use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object_during_your_turn, equip};
use cantrip_mechanics::for_mirrodin;
use cantrip_mechanics::statics::{have_first_strike, have_trample};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[for_mirrodin::TRIGGER, equip(mana("{2}{R}"), "Equip {2}{R}")],
    statics: &[
        static_ability(Layer::Ability, attached_object_during_your_turn, have_first_strike, "During your turn, equipped creature has first strike."),
        static_ability(Layer::Ability, attached_object_during_your_turn, have_trample, "During your turn, equipped creature has trample."),
    ],
    ..oracle::HEXGOLD_HALBERD
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
