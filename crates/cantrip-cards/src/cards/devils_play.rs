use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target_x),
    ways: &[flashback::way(cost("{X}{R}{R}{R}"), "Flashback {X}{R}{R}{R}")],
    ..oracle::DEVILS_PLAY
};
