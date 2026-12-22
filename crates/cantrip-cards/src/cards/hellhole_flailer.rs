use cantrip_api::*;
use cantrip_mechanics::{effects, targets, unleash};
use cantrip_oracle as oracle;

/// "{2}{B}{R}, Sacrifice this creature: It deals damage equal to its power to target player or planeswalker." The sacrifice is
/// a cost (CR 601.2h), so its power is read as it last was on the battlefield (CR 608.2h). Unleash (CR 702.98): it enters with a
/// +1/+1 counter or not, and with a counter it can't block.
pub static CARD: CardDef = CardDef {
    enters: Some(unleash::enters),
    statics: &[unleash::CANT_BLOCK],
    abilities: &[ability(
        cost("{2}{B}{R}").and(SACRIFICE_THIS),
        effects::this_deals_damage_equal_to_its_power_to_first_target,
        "{2}{B}{R}, Sacrifice this creature: It deals damage equal to its power to target player or planeswalker.",
    )
    .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::HELLHOLE_FLAILER
};
