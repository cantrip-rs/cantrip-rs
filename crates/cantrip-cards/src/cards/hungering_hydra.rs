use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Put that many +1/+1 counters on it" (CR 120.2, 122.1): the damage dealt at once, the trigger's amount. A Hydra that has
/// left the battlefield is another object and gets none ("it must survive the damage to get the counters", CR 400.7).
fn that_many_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, item.matched_damage_amount() as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "This creature can't be blocked by more than one creature" (CR 509.1b).
    keywords: Keywords::of(&[Keyword::CantBeBlockedByMoreThanOne]),
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[triggered(
        triggers::THIS_TAKES_DAMAGE,
        that_many_counters,
        "Whenever this creature is dealt damage, put that many +1/+1 counters on it.",
    )
    .damage_amount()],
    ..oracle::HUNGERING_HYDRA
};
