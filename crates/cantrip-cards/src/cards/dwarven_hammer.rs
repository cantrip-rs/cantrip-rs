use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, pay_then_create_a_token_then_attach_this};
use cantrip_mechanics::statics::{have_trample, plus_pt};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| pay_then_create_a_token_then_attach_this(g, item, mana("{2}"), &tokens::DWARF_BERSERKER),
            "When this Equipment enters, you may pay {2}. If you do, create a 2/1 red Dwarf Berserker creature token, then attach this Equipment to it.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_trample, "Equipped creature gets +3/+0 and has trample."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<3, 0>, "Equipped creature gets +3/+0 and has trample.").continues(),
    ],
    ..oracle::DWARVEN_HAMMER
};

pub static EXTRA: &[&CardDef] = &[&tokens::DWARF_BERSERKER];
