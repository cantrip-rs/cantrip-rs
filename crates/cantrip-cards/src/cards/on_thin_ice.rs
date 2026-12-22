use cantrip_api::*;
use cantrip_mechanics::{exile_target_until_leaves_effect, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Enchant snow land you control" (CR 303.4): the Aura is attached to a snow land its controller controls; the target is judged
/// again as the Aura's ability resolves (CR 608.2b).
/// "When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield" (CR 610.3, 603.1):
/// the card returns, a new object, when the Aura leaves; if it has left before the ability resolves, nothing is exiled (CR 610.3b).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::SNOW_LAND_YOU_CONTROL),
    abilities: &[triggered(
        THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::ON_THIN_ICE
};
