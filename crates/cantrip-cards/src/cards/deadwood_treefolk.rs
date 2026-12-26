use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, vanishing};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<3>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(
            triggers::THIS_ENTERS_OR_LEAVES,
            effects::return_first_target_to_hand,
            "When this creature enters or leaves the battlefield, return another target creature card from your graveyard to your hand.",
        )
        .targets(&[targets::ANOTHER_CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::DEADWOOD_TREEFOLK
};
