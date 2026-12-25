use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{3}{W}: Creatures you control get +1/+1 and gain vigilance until end of turn. Activate only during your turn." (CR 611.2c, 702.20)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{W}"),
        effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Vigilance]).0 }>,
        "{3}{W}: Creatures you control get +1/+1 and gain vigilance until end of turn. Activate only during your turn. (Attacking doesn't cause them to tap.)",
    )
    .timing(Timing::OwnTurn)],
    ..oracle::STEADFAST_UNICORN
};
