use cantrip_api::*;
use cantrip_mechanics::{flashback, target_player_sacrifices_a_creature, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_sacrifices_a_creature),
    ways: &[flashback::way(cost("{5}{B}{B}"), "Flashback {5}{B}{B}")],
    ..oracle::CHAINERS_EDICT
};
