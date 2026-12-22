use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature enters with four +1/+1 counters on it." (CR 614.1c, 122.1) and "Remove a +1/+1 counter from this creature:
/// Add {C}." A mana ability (CR 605.1a) whose cost is removing a counter (CR 118.3).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(remove_counters(CounterKind::PlusOne, 1), add(Mana::C), "Remove a +1/+1 counter from this creature: Add {C}.")],
    enters: Some(effects::enters_with_plus_one_counters::<4>),
    ..oracle::WORKHORSE
};
