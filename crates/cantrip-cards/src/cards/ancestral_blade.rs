use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, create_a_token_then_attach_this, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| create_a_token_then_attach_this(g, item, &tokens::SOLDIER),
            "When this Equipment enters, create a 1/1 white Soldier creature token, then attach this Equipment to it.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1.")],
    ..oracle::ANCESTRAL_BLADE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
