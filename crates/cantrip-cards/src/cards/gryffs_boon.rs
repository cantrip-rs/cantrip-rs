use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, return_this_to_the_battlefield_attached_to_first_target};
use cantrip_mechanics::statics::{have_flying, plus_pt};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Enchant creature" (CR 303.4), "Enchanted creature gets +1/+0 and has flying" (CR 613.1f, 613.4c), and the ability that returns it
/// from its owner's graveyard attached to the target (CR 113.6m, 602.5d).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(
        cost("{3}{W}"),
        return_this_to_the_battlefield_attached_to_first_target,
        "{3}{W}: Return this card from your graveyard to the battlefield attached to target creature. Activate only as a sorcery.",
    )
    .targets(&[targets::CREATURE])
    .from(ZoneKind::Graveyard)
    .sorcery_speed()],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying, "Enchanted creature gets +1/+0 and has flying."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Enchanted creature gets +1/+0 and has flying.").continues(),
    ],
    ..oracle::GRYFFS_BOON
};
