use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, pay_then_create_a_token_then_attach_this};
use cantrip_mechanics::statics::{have_menace, plus_pt};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| pay_then_create_a_token_then_attach_this(g, item, mana("{2}{B}"), &tokens::ZOMBIE_BERSERKER),
            "When this Equipment enters, you may pay {2}{B}. If you do, create a 2/2 black Zombie Berserker creature token, then attach this Equipment to it.",
        ),
        equip(mana("{4}"), "Equip {4}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_menace, "Equipped creature gets +2/+2 and has menace."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2 and has menace.").continues(),
    ],
    ..oracle::DRAUGRS_HELM
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_BERSERKER];
