use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{5}{W}, {T}: Other creatures you control get +1/+1 until end of turn." (CR 611.2c)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}{W}, {T}"),
        effects::other_creatures_you_control_get::<1, 1>,
        "{5}{W}, {T}: Other creatures you control get +1/+1 until end of turn.",
    )],
    ..oracle::WAR_SCREECHER
};
