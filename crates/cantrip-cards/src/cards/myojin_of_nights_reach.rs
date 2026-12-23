use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "Each opponent discards their hand" (CR 701.9a, 101.4): every opponent's whole hand, all at once, nobody choosing.
fn each_opponent_discards_their_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hands: Vec<ObjectId> = g
        .state()
        .apnap()
        .filter(|&p| p != item.controller)
        .flat_map(|p| g.state().zone(Zone::hand(p)).to_vec())
        .collect();
    g.discard_together(&hands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters_if_cast_from_your_hand::<{ CounterKind::Divinity as usize }, 1>),
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_with_a_counter_of_kind::<{ CounterKind::Divinity as usize }>,
        statics::have_indestructible,
        "This creature has indestructible as long as it has a divinity counter on it.",
    )],
    abilities: &[ability(
        remove_counters(CounterKind::Divinity, 1),
        each_opponent_discards_their_hand,
        "Remove a divinity counter from this creature: Each opponent discards their hand.",
    )],
    ..oracle::MYOJIN_OF_NIGHTS_REACH
};
