use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When Sharuum enters, you may return target artifact card from your graveyard to the battlefield." (CR 603.6a, 115.1,
/// 608.2d, 110.2a): the target is chosen as the ability is put on the stack, and whether to return it as it resolves. Flying is
/// the core's.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::may_return_first_target_to_battlefield,
        "When Sharuum enters, you may return target artifact card from your graveyard to the battlefield.",
    )
    .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::SHARUUM_THE_HEGEMON
};
