use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{exile_target_until_leaves_effect, lands, targets};
use cantrip_oracle as oracle;

/// "Enchant Mountain you control" (CR 702.5a, 303.4c, 704.5m): a permanent with the land type Mountain, read through this Aura's
/// words (CR 612.2), that its controller controls; the Aura goes to the graveyard when it stops being either. "When this Aura
/// enters, exile target creature an opponent controls until this Aura leaves the battlefield." (CR 610.3, 610.3b.)
pub static CARD: CardDef = CardDef {
    enchant: Some(target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Mountain) }>)),
    abilities: &[triggered(
        THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::CHAINED_TO_THE_ROCKS
};
