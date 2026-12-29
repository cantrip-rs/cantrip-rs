use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, this creature gains vigilance until end of turn." (CR 603.2, 702.20b, 611.2a):
/// the vigilance is granted to this creature as the trigger resolves, until the cleanup step of this turn.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Vigilance),
        "Landfall \u{2014} Whenever a land you control enters, this creature gains vigilance until end of turn.",
    )],
    ..oracle::SNAPPING_CREEPER
};
