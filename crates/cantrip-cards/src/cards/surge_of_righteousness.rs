use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target black or red creature that's attacking or blocking" (CR 115.1, 105.2, 506.4): either color is enough, each read through the
/// spell's own words.
fn black_or_red_attacking_or_blocking(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::creature_of_either_color::<{ Color::Black as u8 }, { Color::Red as u8 }>().filter)(q, asker, t)
        && targets::attacking_or_blocking_creature_filter(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(black_or_red_attacking_or_blocking)], effects::destroy_first_target_and_gain_life::<2>),
    ..oracle::SURGE_OF_RIGHTEOUSNESS
};
