use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control attacks, put a charge counter on this enchantment" (CR 508.3a, 122.1): the enchantment
/// itself, whichever creature attacked. A creature that is put onto the battlefield attacking does not trigger this.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_YOU_CONTROL_ATTACKS,
            effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>,
            "Whenever a creature you control attacks, put a charge counter on this enchantment.",
        ),
        // "Remove a charge counter from this enchantment: Add one mana of any color." (CR 605.1a, 122.1)
        mana_ability(remove_counters(CounterKind::Charge, 1), add_any_color(1), "Remove a charge counter from this enchantment: Add one mana of any color."),
    ],
    ..oracle::DRUIDS_REPOSITORY
};
