use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters_if_cast_from_your_hand::<{ CounterKind::Divinity as usize }, 1>),
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_with_a_counter_of_kind::<{ CounterKind::Divinity as usize }>,
        statics::have_indestructible,
        "Myojin of Infinite Rage has indestructible as long as it has a divinity counter on it.",
    )],
    abilities: &[ability(
        remove_counters(CounterKind::Divinity, 1),
        effects::destroy_all_of_type::<{ CardType::Land as u8 }>,
        "Remove a divinity counter from Myojin of Infinite Rage: Destroy all lands.",
    )],
    ..oracle::MYOJIN_OF_INFINITE_RAGE
};
