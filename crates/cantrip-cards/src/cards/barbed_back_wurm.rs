use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target green creature blocking this creature" (CR 115.1, 509.1g): `targets::creature_of_color`, the color read through the words of this
/// creature's text (CR 612.2), that is also `targets::CREATURE_BLOCKING_SOURCE`.
fn green_creature_blocking_this(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::creature_of_color::<{ Color::Green as u8 }>().filter)(q, asker, t) && (targets::CREATURE_BLOCKING_SOURCE.filter)(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{B}"), effects::target_creature_gets::<-1, -1>, "{B}: Target green creature blocking this creature gets -1/-1 until end of turn.")
        .targets(&[target(green_creature_blocking_this)])],
    ..oracle::BARBED_BACK_WURM
};
