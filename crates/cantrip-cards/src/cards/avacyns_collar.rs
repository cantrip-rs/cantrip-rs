use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_vigilance, plus_pt};
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::ATTACHED_HUMAN_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ATTACHED_HUMAN_DIES,
            tokens::create_a_white_flying_spirit,
            "Whenever equipped creature dies, if it was a Human, create a 1/1 white Spirit creature token with flying.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_vigilance, "Equipped creature gets +1/+0 and has vigilance."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0 and has vigilance.").continues(),
    ],
    ..oracle::AVACYNS_COLLAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
