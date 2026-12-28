use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, this creature gains intimidate until end of turn" (CR 603.2, 611.2a, 702.13):
/// the landfall trigger of a land you control entering (`triggers::LANDFALL`), and the keyword lasts until the cleanup step.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Intimidate),
        "Landfall — Whenever a land you control enters, this creature gains intimidate until end of turn.",
    )],
    ..oracle::SURRAKAR_MARAUDER
};
