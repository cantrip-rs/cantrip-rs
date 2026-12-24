use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Your opponents play with their hands revealed." (CR 604.1): every player other than the controller of this
/// permanent, and nobody else.
fn opponents_hand_revealed(_: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    player != asker.controller
}

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::HandRevealed(opponents_hand_revealed)],
    ..oracle::TELEPATHY
};
