use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, pay_then_create_a_token_then_attach_this};
use cantrip_mechanics::statics::{grant_delayed_ability, have_hexproof, itself_while_untapped, plus_pt};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| pay_then_create_a_token_then_attach_this(g, item, mana("{3}{U}"), &tokens::GIANT_WIZARD),
            "When this Equipment enters, you may pay {3}{U}. If you do, create a 4/4 blue Giant Wizard creature token, then attach this Equipment to it.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    // The creature's own static ability: it has hexproof while it is untapped, and loses it with its other abilities.
    delayed: &[granted_static_ability(Layer::Ability, itself_while_untapped, have_hexproof, "This creature has hexproof as long as it's untapped.")],
    statics: &[
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, "Equipped creature gets +0/+1 and has \"This creature has hexproof as long as it's untapped.\""),
        static_ability(Layer::PtModify, attached_object, plus_pt::<0, 1>, "Equipped creature gets +0/+1 and has \"This creature has hexproof as long as it's untapped.\"").continues(),
    ],
    ..oracle::GIANTS_AMULET
};

pub static EXTRA: &[&CardDef] = &[&tokens::GIANT_WIZARD];
