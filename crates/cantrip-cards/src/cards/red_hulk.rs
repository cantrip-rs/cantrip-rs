use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever Red Hulk is dealt damage, put a +1/+1 counter on him. When you do, he deals damage equal to the number of +1/+1
/// counters on him to any other target." (CR 120.2, 122.1, 603.12): the counter goes on him if he is still the object that was
/// dealt the damage (CR 400.7), and the reflexive ability exists only if it was put on (CR 603.12). Damage dealt by several sources
/// at once triggers it once (CR 603.2c).
fn counter_then_reflex(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.obj(item.object).counters(CounterKind::PlusOne);
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    if g.obj(item.object).counters(CounterKind::PlusOne) > before {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
    }
    Ok(())
}

/// Reach and trample are core keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_TAKES_DAMAGE,
        counter_then_reflex,
        "Enrage \u{2014} Whenever Red Hulk is dealt damage, put a +1/+1 counter on him. When you do, he deals damage equal to the number of +1/+1 counters on him to any other target.",
    ).damage_amount()],
    delayed: &[delayed_trigger(
        effects::this_deals_damage_for_each_counter_on_it_to_first_target::<{ CounterKind::PlusOne as usize }>,
        "When you do, he deals damage equal to the number of +1/+1 counters on him to any other target.",
    )
    .targets(&[targets::ANY_OTHER_TARGET])],
    ..oracle::RED_HULK
};
