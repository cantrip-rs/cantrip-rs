use cantrip_api::*;
use cantrip_mechanics::effects::return_first_target_to_hand;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            return_first_target_to_hand,
            "When this creature enters, return target artifact or creature card from your graveyard to your hand.",
        )
        .targets(&[targets::ARTIFACT_OR_CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::RESTORATION_GEARSMITH
};
