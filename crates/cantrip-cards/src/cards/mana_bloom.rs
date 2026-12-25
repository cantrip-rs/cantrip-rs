use cantrip_api::*;
use cantrip_mechanics::effects::{enters_with_x_counters, return_this_to_hand};
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

/// "If this enchantment has no charge counters on it": the intervening "if" (CR 603.4), asked as the upkeep begins and again as
/// the ability resolves.
fn no_charge_counters(q: &dyn Query, me: &Asker) -> bool {
    q.obj(me.source).counters(CounterKind::Charge) == 0
}

pub static CARD: CardDef = CardDef {
    // "This enchantment enters with X charge counters on it." (CR 614.1c, 107.3m)
    enters: Some(enters_with_x_counters::<{ CounterKind::Charge as usize }>),
    abilities: &[
        mana_ability(
            remove_counters(CounterKind::Charge, 1),
            add_any_color(1),
            "Remove a charge counter from this enchantment: Add one mana of any color. Activate only once each turn.",
        )
        .once_each_turn(),
        triggered(
            YOUR_UPKEEP,
            return_this_to_hand,
            "At the beginning of your upkeep, if this enchantment has no charge counters on it, return it to its owner's hand.",
        )
        .condition(no_charge_counters),
    ],
    ..oracle::MANA_BLOOM
};
