use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt};
use cantrip_mechanics::targets;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

const TEXT: &str =
    "Enchanted creature gets +0/+3 and has \"Whenever this creature attacks, create a Food token.\" (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")";

/// "Enchanted creature gets +0/+3 and has [the ability]" is one effect in two layers (CR 613.6): the ability first (CR 613.1f), then
/// the toughness (CR 613.4c). The ability is the creature's own, so its controller makes the Food.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(THIS_ATTACKS, tokens::create_a_food_token, "Whenever this creature attacks, create a Food token.")],
    statics: &[
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, TEXT),
        static_ability(Layer::PtModify, attached_object, plus_pt::<0, 3>, TEXT).continues(),
    ],
    ..oracle::CREEPING_CRYSTAL_COATING
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
