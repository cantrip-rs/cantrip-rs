use cantrip_api::*;
use cantrip_mechanics::{effects, hand, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters_if_cast_from_your_hand::<{ CounterKind::Divinity as usize }, 1>),
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_with_a_counter_of_kind::<{ CounterKind::Divinity as usize }>,
        statics::have_indestructible,
        "Myojin of Life's Web has indestructible as long as it has a divinity counter on it.",
    )],
    abilities: &[ability(
        remove_counters(CounterKind::Divinity, 1),
        hand::put_any_number_of_creature_cards_onto_battlefield,
        "Remove a divinity counter from Myojin of Life's Web: Put any number of creature cards from your hand onto the battlefield.",
    )],
    ..oracle::MYOJIN_OF_LIFES_WEB
};
