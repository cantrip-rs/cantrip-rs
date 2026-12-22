use cantrip_api::*;
use cantrip_mechanics::{effects, persist, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: It deals damage equal to its power to target creature with flying." The sacrifice is a cost
/// (CR 601.2h), so the creature is gone when this resolves and deals damage equal to its power as it last existed on the
/// battlefield (CR 113.7a, 608.2h). Persist (CR 702.79) then returns it, since sacrifice is dying (CR 700.4).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            SACRIFICE_THIS,
            effects::this_deals_damage_equal_to_its_power_to_first_target,
            "Sacrifice this creature: It deals damage equal to its power to target creature with flying.",
        )
        .targets(&[targets::CREATURE_WITH_FLYING]),
        persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)"),
    ],
    ..oracle::AERIE_OUPHES
};
