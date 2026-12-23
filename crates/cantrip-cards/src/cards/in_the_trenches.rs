use cantrip_api::*;
use cantrip_mechanics::statics::CREATURES_YOU_CONTROL_GET_PLUS_ONE;
use cantrip_mechanics::{exile_target_until_leaves_effect, targets};
use cantrip_oracle as oracle;

/// "Creatures you control get +1/+1." (CR 604.1, 613.4c): the same static as Glorious Anthem.
///
/// "{5}{W}: Exile target nonland permanent you don't control until this enchantment leaves the battlefield. Activate only
/// as a sorcery and only once." (CR 602.5b, 602.5d, 610.3): sorcery speed, and once for this object in all, not once a
/// turn. A permanent that leaves and returns is another object, so it may activate again then.
pub static CARD: CardDef = CardDef {
    statics: &[CREATURES_YOU_CONTROL_GET_PLUS_ONE],
    abilities: &[ability(cost("{5}{W}"), exile_target_until_leaves_effect, "{5}{W}: Exile target nonland permanent you don't control until this enchantment leaves the battlefield. Activate only as a sorcery and only once.")
        .targets(&[targets::NONLAND_PERMANENT_YOU_DONT_CONTROL])
        .sorcery_speed()
        .once()],
    ..oracle::IN_THE_TRENCHES
};
