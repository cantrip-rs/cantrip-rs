use cantrip_api::*;
use cantrip_mechanics::{effects, reinforce};
use cantrip_oracle as oracle;

/// "This creature enters with X +1/+1 counters on it" (CR 107.3): the announced X, through the shared `enters_with_x_counters`.
/// "Reinforce X—{X}{G}{G}" (CR 702.77a): from hand, with X announced when it is activated, X +1/+1 counters go on the target
/// creature (`reinforce::x_ability`).
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[reinforce::x_ability(
        mana("{X}{G}{G}"),
        "Reinforce X\u{2014}{X}{G}{G} ({X}{G}{G}, Discard this card: Put X +1/+1 counters on target creature.)",
    )],
    ..oracle::WRENS_RUN_HYDRA
};
