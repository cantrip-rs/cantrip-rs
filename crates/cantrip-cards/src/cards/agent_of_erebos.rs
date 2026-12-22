use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever this creature or another enchantment you control enters, exile target player's graveyard." (CR 603.6a,
    // 700.7, 404.1)
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        effects::exile_first_target_players_graveyard,
        "Constellation — Whenever this creature or another enchantment you control enters, exile target player's graveyard.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::AGENT_OF_EREBOS
};
