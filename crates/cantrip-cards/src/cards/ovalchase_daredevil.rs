use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever an artifact you control enters, you may return this card from your graveyard to your hand." (CR 113.6k)
        triggered(
            triggers::ARTIFACT_YOU_CONTROL_ENTERS,
            effects::may_return_this_card_to_hand,
            "Whenever an artifact you control enters, you may return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::OVALCHASE_DAREDEVIL
};
