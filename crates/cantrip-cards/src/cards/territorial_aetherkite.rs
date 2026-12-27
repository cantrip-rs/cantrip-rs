use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You get {E}{E} (two energy counters). Then you may pay one or more {E}. When you do, ..." (CR 107.14, 603.12): the reflexive
/// ability triggers once however many were paid (CR 603.12a), and carries that number.
fn get_two_energy_then_pay_one_or_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::you_get_energy::<2>(g, item)?;
    let paid = effects::pay_any_energy(g, item)?;
    if paid > 0 {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None, paid);
    }
    Ok(())
}

/// "This creature deals that much damage to each other creature" (CR 120.3): the number paid is the trigger's X.
fn damage_each_other_creature_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_where(g, item, u32::from(item.x), |_, id| id != item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        get_two_energy_then_pay_one_or_more,
        "When this creature enters, you get {E}{E} (two energy counters). Then you may pay one or more {E}. When you do, this creature deals that much damage to each other creature.",
    )],
    delayed: &[delayed_trigger(damage_each_other_creature_that_much, "When you do, this creature deals that much damage to each other creature.")],
    ..oracle::TERRITORIAL_AETHERKITE
};
