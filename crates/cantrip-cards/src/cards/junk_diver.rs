use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(
        triggers::THIS_DIES,
        effects::return_first_target_to_hand,
        "When this creature dies, return another target artifact card from your graveyard to your hand.",
    )
    .targets(&[targets::ANOTHER_ARTIFACT_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::JUNK_DIVER
};
