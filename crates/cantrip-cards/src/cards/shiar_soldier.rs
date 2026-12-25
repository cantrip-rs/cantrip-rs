use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(TAP),
        effects::return_first_target_to_hand,
        "{U}, {T}: Return another target permanent you control to its owner's hand. Activate only during your turn.",
    )
    .targets(&[targets::ANOTHER_PERMANENT_YOU_CONTROL])
    .timing(Timing::OwnTurn)],
    ..oracle::SHIAR_SOLDIER
};
