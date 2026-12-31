use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_DIES,
        effects::return_first_target_to_hand,
        "When this creature enters or dies, return up to one target Aura or Equipment card from your graveyard to your hand.",
    )
    .targets(&[up_to_one(targets::aura_or_equipment_card_in_your_graveyard)])],
    ..oracle::SUPER_MUTANT_SCAVENGER
};
