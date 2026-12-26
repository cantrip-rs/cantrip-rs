use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "Play with the top card of your library revealed. You may play lands from the top of your library." (CR 401.5, 305.1)
/// "Landfall — Whenever a land you control enters, you gain 1 life."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(LANDFALL, |g, item| effects::gain_life(g, item, 1), "Landfall \u{2014} Whenever a land you control enters, you gain 1 life.")],
    play_rules: &[PlayRule::RevealLibraryTop, PlayRule::LibraryTopLands],
    ..oracle::COURSER_OF_KRUPHIX
};
