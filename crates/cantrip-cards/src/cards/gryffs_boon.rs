use cantrip_api::*;
use cantrip_mechanics::{attach::{attached_object, return_this_to_the_battlefield_attached_to_first_target}, statics::{have_flying, plus_pt}, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(
        cost("{3}{W}"),
        return_this_to_the_battlefield_attached_to_first_target,
        "{3}{W}: Return this card from your graveyard to the battlefield attached to target creature. Activate only as a sorcery.",
    )
    .targets(&[targets::CREATURE])
    // It returns this card from the graveyard, so it functions only there (CR 113.6m).
    .from(ZoneKind::Graveyard)
    .sorcery_speed()],
    statics: &[
        // Flying is layer 6 and the +1/+0 is layer 7c: the P/T part is the later part that continues (CR 613.6).
        static_ability(Layer::Ability, attached_object, have_flying, "Enchanted creature gets +1/+0 and has flying."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Enchanted creature gets +1/+0 and has flying.").continues(),
    ],
    ..oracle::GRYFFS_BOON
};
