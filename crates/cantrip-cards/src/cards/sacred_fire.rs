use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], |g, item| effects::damage_target_and_gain_life(g, item, 2, 2)),
    ways: &[flashback::way(cost("{4}{R}{W}"), "Flashback {4}{R}{W}")],
    ..oracle::SACRED_FIRE
};
