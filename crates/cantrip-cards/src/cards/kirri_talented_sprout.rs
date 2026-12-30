use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Plant, Treefolk, or land card from your graveyard" (CR 115.1, 205.3m): a card of either creature type, whatever its card
/// types, or a land card; one that is several of these is one target.
fn plant_treefolk_or_land_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Land])
        || targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Plant, Subtype::Treefolk])
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_either_subtype_you_control::<{ lands::sub(Subtype::Plant) }, { lands::sub(Subtype::Treefolk) }>,
        statics::plus_pt::<2, 0>,
        "Other Plants and Treefolk you control get +2/+0.",
    )],
    abilities: &[triggered(
        triggers::EACH_OF_YOUR_POSTCOMBAT_MAIN_PHASES,
        effects::return_first_target_to_hand,
        "At the beginning of each of your postcombat main phases, return target Plant, Treefolk, or land card from your graveyard to your hand.",
    )
    .targets(&[target(plant_treefolk_or_land_card)])],
    ..oracle::KIRRI_TALENTED_SPROUT
};
