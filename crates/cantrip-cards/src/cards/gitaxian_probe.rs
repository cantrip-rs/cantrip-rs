use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

/// "Look at target player's hand. Draw a card." (CR 701.20e, 121.1): the look is recorded card by card (`Game::look_at`, `Event::Looked`),
/// so what its caster has seen is known to the history and the view.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], hand::look_at_target_players_hand_then_draw_a_card),
    ..oracle::GITAXIAN_PROBE
};
