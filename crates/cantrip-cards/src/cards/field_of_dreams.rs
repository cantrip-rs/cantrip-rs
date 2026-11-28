use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Players play with the top card of their libraries revealed." (CR 401.5). Its being a world
/// permanent (CR 704.5k) is the "World" supertype of its type line.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::PlayersRevealLibraryTop],
    ..oracle::FIELD_OF_DREAMS
};
