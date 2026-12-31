use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target black or red permanent" (CR 115.1, 105.2): a permanent that is either color, alone or among others, its colors read
/// through the layers and the color words through the spell's text (CR 612.2).
fn black_or_red_permanent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::permanent_of_color::<{ Color::Black as u8 }>().filter)(q, asker, t)
        || (targets::permanent_of_color::<{ Color::Red as u8 }>().filter)(q, asker, t)
}

/// "Exile target black or red permanent." (CR 701.13a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(black_or_red_permanent)], effects::exile_first_target),
    ..oracle::CELESTIAL_PURGE
};
