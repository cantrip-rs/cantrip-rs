use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent loses life, that player mills that many cards." One trigger for each opponent each time that
/// opponent loses life - damage (CR 120.3a), a loss effect, paid life (CR 119.4) or a life total set lower (CR 119.5) alike
/// (CR 603.2) - with that loss's amount.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::LIFE_CHANGE, triggers::opponent_loses_life),
        effects::that_player_mills_that_many,
        "Whenever an opponent loses life, that player mills that many cards. (Damage causes loss of life.)",
    )],
    ..oracle::MINDCRANK
};
