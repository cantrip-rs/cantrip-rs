use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Night: "Target creature gets -1/-1 until end of turn."
pub static NIGHT: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-1, -1>),
    ..oracle::NIGHT
};

/// Day: "Creatures target player controls get +1/+1 until end of turn." The creatures are those the player controls as it
/// resolves (CR 611.2c), and the player may be an opponent.
pub static DAY: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::creatures_target_player_controls_get::<0, 1, 1>),
    ..oracle::DAY
};

pub static CARD: CardDef = CardDef { split: Some((&NIGHT, &DAY)), ..oracle::NIGHT_DAY };

pub static EXTRA: &[&CardDef] = &[&NIGHT, &DAY];
