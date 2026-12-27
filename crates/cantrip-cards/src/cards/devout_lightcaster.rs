use cantrip_api::*;
use cantrip_mechanics::{effects, protection, targets, triggers};
use cantrip_oracle as oracle;

/// "Protection from black" (CR 702.16a) and "When this creature enters, exile target black permanent." (CR 603.6a): the
/// target is a permanent that is black as the layers give it now, alone or among other colors (CR 105.2).
pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Black as u8 }>("Protection from black")],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::exile_first_target,
        "When this creature enters, exile target black permanent.",
    )
    .targets(&[targets::permanent_of_color::<{ Color::Black as u8 }>()])],
    ..oracle::DEVOUT_LIGHTCASTER
};
