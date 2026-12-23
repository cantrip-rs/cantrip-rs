use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, return target artifact card with mana value 1 or less from your graveyard to your hand.")
            .targets(&[targets::ARTIFACT_CARD_WITH_MANA_VALUE_1_OR_LESS_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::LEONIN_SQUIRE
};
