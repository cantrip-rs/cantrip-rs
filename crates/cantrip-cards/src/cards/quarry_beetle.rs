use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you may return target land card from your graveyard to the battlefield": the "may" is asked as the
/// ability resolves (CR 603.5), and the land is put onto the battlefield, not played (the 2017-07-14 ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::may_return_first_target_to_battlefield,
        "When this creature enters, you may return target land card from your graveyard to the battlefield.",
    )
    .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::QUARRY_BEETLE
};
