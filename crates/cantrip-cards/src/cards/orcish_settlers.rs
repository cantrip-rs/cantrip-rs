use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{X}{X}{R}, {T}, Sacrifice this creature: Destroy X target lands." X is announced first, and the X target lands are chosen
/// after it (CR 601.2b-c, 107.3a); the cost counts X twice. The sacrifice is paid as a cost (CR 602.2b), so the creature is not
/// on the battlefield when the lands are destroyed, and it does not matter to them.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}{X}{R}").and(TAP).and(SACRIFICE_THIS), effects::destroy_each_target, "{X}{X}{R}, {T}, Sacrifice this creature: Destroy X target lands.")
        .targets(&[targets::LAND.counted()])],
    ..oracle::ORCISH_SETTLERS
};
