use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature enters with two -1/-1 counters on it." (CR 614.1c, 122.1) and "Remove a -1/-1 counter from this creature:
/// Add one mana of any color." A mana ability (CR 605.1a) whose cost is removing a counter (CR 118.3).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(remove_counters(CounterKind::MinusOne, 1), add_any_color(1), "Remove a -1/-1 counter from this creature: Add one mana of any color.")],
    enters: Some(effects::enters_with_minus_one_counters::<2>),
    ..oracle::MORSELHOARDER
};
