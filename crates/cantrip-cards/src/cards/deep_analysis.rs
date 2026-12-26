use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::first_target_player_draws::<2>),
    // "Flashback—{1}{U}, Pay 3 life." (CR 702.34a, 118.9): the life is part of the flashback cost, paid with the mana.
    ways: &[flashback::way(cost("{1}{U}").and(life(3)), "Flashback\u{2014}{1}{U}, Pay 3 life.")],
    ..oracle::DEEP_ANALYSIS
};
