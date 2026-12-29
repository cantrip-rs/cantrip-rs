use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{4}{W}: This creature gets +1/+2 until end of turn." (CR 602.2, 611.2a). Vigilance is the printed keyword in the
/// Oracle definition, so the attack does not tap it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}{W}"), effects::this_gets::<1, 2>, "{4}{W}: This creature gets +1/+2 until end of turn.")],
    ..oracle::LIONHEART_MAVERICK
};
