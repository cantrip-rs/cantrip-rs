use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-2, -2>),
    ways: &[flashback::way(cost("{1}{B}").and(life(3)), "Flashback\u{2014}{1}{B}, Pay 3 life.")],
    ..oracle::CRIPPLING_FATIGUE
};
