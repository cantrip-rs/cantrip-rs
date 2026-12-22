use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever this creature or another enchantment you control enters, each opponent discards a card." (CR 603.6a,
    // 700.7, 701.9a)
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        effects::each_opponent_discards_a_card,
        "Constellation — Whenever this creature or another enchantment you control enters, each opponent discards a card.",
    )],
    ..oracle::THOUGHTRENDER_LAMIA
};
