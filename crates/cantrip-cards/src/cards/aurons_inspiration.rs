use cantrip_api::*;
use cantrip_mechanics::{effects, flashback};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::attacking_creatures_get_until_end_of_turn::<2, 0>),
    ways: &[flashback::way(cost("{2}{W}{W}"), "Flashback {2}{W}{W}")],
    ..oracle::AURONS_INSPIRATION
};
