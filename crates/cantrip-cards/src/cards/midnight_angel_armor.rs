use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, create_a_token_then_attach_this, equip};
use cantrip_mechanics::statics::{have_flying_and_vigilance, plus_pt};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // CR 111.1, 701.3a: the token is made first, then this Equipment is attached to it.
        triggered(
            triggers::THIS_ENTERS,
            |g, item| create_a_token_then_attach_this(g, item, &tokens::SOLDIER),
            "When this Equipment enters, create a 1/1 white Soldier creature token, then attach this Equipment to it.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying_and_vigilance, "Equipped creature gets +3/+3 and has flying and vigilance."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<3, 3>, "Equipped creature gets +3/+3 and has flying and vigilance.").continues(),
    ],
    ..oracle::MIDNIGHT_ANGEL_ARMOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
