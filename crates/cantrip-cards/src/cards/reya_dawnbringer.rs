use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you may return target creature card from your graveyard to the battlefield." (CR 603.3d, 603.5): the
/// target is chosen as the ability goes on the stack, the choice to return it as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::may_return_first_target_to_battlefield,
        "At the beginning of your upkeep, you may return target creature card from your graveyard to the battlefield.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::REYA_DAWNBRINGER
};
