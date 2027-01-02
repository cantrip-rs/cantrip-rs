use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // One trigger for each creature, however many it deals combat damage to at once (the ruling).
        triggered(
            triggers::CREATURE_YOU_CONTROL_DEALS_COMBAT_DAMAGE,
            effects::counters_on_self::<{ CounterKind::Blaze as usize }, 1>,
            "Whenever a creature you control deals combat damage, put a blaze counter on this enchantment.",
        ),
        ability(remove_counters(CounterKind::Blaze, 5), effects::damage_first_target::<5>, "Remove five blaze counters from this enchantment: It deals 5 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::FIVE_ALARM_FIRE
};
