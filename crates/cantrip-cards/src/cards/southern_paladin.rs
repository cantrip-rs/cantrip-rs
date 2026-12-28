use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{W}{W}, {T}: Destroy target red permanent." (CR 602.2, 701.8).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}{W}").and(TAP), effects::destroy_first_target, "{W}{W}, {T}: Destroy target red permanent.")
        .targets(&[targets::permanent_of_color::<{ Color::Red as u8 }>()])],
    ..oracle::SOUTHERN_PALADIN
};
