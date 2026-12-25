use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Play with the top card of your library revealed" (CR 401.5): the top card is shown to every player; it grants no permission to play it.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::RevealLibraryTop],
    ..oracle::GOBLIN_SPY
};
