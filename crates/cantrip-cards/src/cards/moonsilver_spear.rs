use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics;
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_ATTACKS;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EQUIPPED_CREATURE_ATTACKS,
            tokens::create_a_white_flying_angel,
            "Whenever equipped creature attacks, create a 4/4 white Angel creature token with flying.",
        ),
        equip(mana("{4}"), "Equip {4}"),
    ],
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_first_strike, "Equipped creature has first strike.")],
    ..oracle::MOONSILVER_SPEAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_ANGEL];
