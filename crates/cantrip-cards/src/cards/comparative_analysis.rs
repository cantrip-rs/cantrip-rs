use cantrip_api::*;
use cantrip_mechanics::{effects, surge, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::first_target_player_draws::<2>),
    ways: &[surge::way(mana("{2}{U}"), "Surge {2}{U}")],
    ..oracle::COMPARATIVE_ANALYSIS
};
