use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, triggers};
use cantrip_oracle as oracle;

/// "{T}: This creature deals 1 damage to each opponent." (CR 602.1, 120.3) and "Whenever you cast a colorless spell, untap this
/// creature." (CR 603.2, 701.26b): the spell's colorlessness is read on the stack (CR 105.2c). Devoid is colorless (CR 702.114a).
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        ability(TAP, effects::damage_each_opponent_n::<1>, "{T}: This creature deals 1 damage to each opponent."),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::colorless_spell_you_cast),
            effects::untap_self,
            "Whenever you cast a colorless spell, untap this creature.",
        ),
    ],
    ..oracle::NETTLE_DRONE
};
