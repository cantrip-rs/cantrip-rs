use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{B}{B}, {T}: Destroy target green creature." (CR 602.2, 701.8).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{B}{B}").and(TAP), effects::destroy_first_target, "{B}{B}, {T}: Destroy target green creature.")
        .targets(&[targets::creature_of_color::<{ Color::Green as u8 }>()])],
    ..oracle::EASTERN_PALADIN
};
