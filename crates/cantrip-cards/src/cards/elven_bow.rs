use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, pay_then_create_a_token_then_attach_this};
use cantrip_mechanics::statics::{have_reach, plus_pt};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| pay_then_create_a_token_then_attach_this(g, item, mana("{2}"), &tokens::ELF_WARRIOR),
            "When this Equipment enters, you may pay {2}. If you do, create a 1/1 green Elf Warrior creature token, then attach this Equipment to it.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_reach, "Equipped creature gets +1/+2 and has reach."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 2>, "Equipped creature gets +1/+2 and has reach.").continues(),
    ],
    ..oracle::ELVEN_BOW
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
