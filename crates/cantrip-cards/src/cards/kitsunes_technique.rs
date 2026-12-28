use cantrip_api::*;
use cantrip_mechanics::{effects, sneak, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effects::target_player_mills_half_rounded_up),
    ways: &[sneak::way(mana("{1}{U}"), "Sneak {1}{U}")],
    ..oracle::KITSUNES_TECHNIQUE
};
