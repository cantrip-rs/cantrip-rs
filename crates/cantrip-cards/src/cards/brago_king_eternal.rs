use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_targets, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        // "Exile any number of target nonland permanents you control, then return those cards to the battlefield under their
        // owner's control." (CR 115.1a, 603.3d, 608.2b, 400.7): chosen as the ability is put on the stack; the ones still legal
        // leave together and their cards come back together as new objects, a token not at all (CR 111.7).
        exile_and_return_targets,
        "Whenever Brago deals combat damage to a player, exile any number of target nonland permanents you control, then return those cards to the battlefield under their owner's control.",
    )
    .targets(&[up_to(TargetSpec::ANY_NUMBER, targets::nonland_permanent_you_control_filter)])],
    ..oracle::BRAGO_KING_ETERNAL
};
