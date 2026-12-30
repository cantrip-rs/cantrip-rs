use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{R}, Sacrifice this creature: Target green creature gets +1/+0 and gains first strike until end of turn." The color is
/// checked again as it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(SACRIFICE_THIS),
        effects::target_creature_gets_and_gains_first_strike::<1, 0>,
        "{R}, Sacrifice this creature: Target green creature gets +1/+0 and gains first strike until end of turn.",
    )
    .targets(&[targets::creature_of_color::<{ Color::Green as u8 }>()])],
    ..oracle::LIBERATED_DWARF
};
