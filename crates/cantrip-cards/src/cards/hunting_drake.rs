use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, put target red or green creature on top of its owner's library." (CR 603.1, 115.1, 105.2): the
/// target must be red, green, or both; a creature of another color is not a legal target.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::put_first_target_on_top_of_library,
        "When this creature enters, put target red or green creature on top of its owner's library.",
    )
    .targets(&[targets::creature_of_either_color::<{ Color::Red as u8 }, { Color::Green as u8 }>()])],
    ..oracle::HUNTING_DRAKE
};
