use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more artifact creatures you control deal combat damage to a player, create a token that's a copy of target
/// artifact token you control." (CR 510.2, 603.2c, 111.1, 707.2): one trigger for each player the batch damaged
/// (`.sums_per_subject()`), the copy of an artifact token you control (`targets::ARTIFACT_TOKEN_YOU_CONTROL`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::artifact_creature_you_control_deals_combat_damage_to_player),
        copy::create_token_copy_of_target,
        "Whenever one or more artifact creatures you control deal combat damage to a player, create a token that's a copy of target artifact token you control.",
    )
    .sums_per_subject()
    .targets(&[targets::ARTIFACT_TOKEN_YOU_CONTROL])],
    ..oracle::JURATI_CORDIAL_QUEEN
};
