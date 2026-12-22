use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When Massacre Girl enters, each other creature gets -1/-1 until end of turn. Whenever a creature dies this turn, each creature
/// other than Massacre Girl gets -1/-1 until end of turn." Two sentences, two instructions in order (CR 608.2c): the sweep is fixed
/// for the creatures then on the battlefield (CR 611.2c), then the delayed trigger is made. The creatures the sweep leaves at
/// toughness 0 die only after the ability has resolved (CR 704.3), so the delayed trigger sees those deaths, and every later death
/// this turn, Massacre Girl's own included, starts another sweep (CR 603.7b).
fn enters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::other_creatures_get::<-1, -1>(g, item)?;
    g.end_sentence();
    g.delayed_trigger(DelayedWhen::ThisTurn, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        enters,
        "When Massacre Girl enters, each other creature gets -1/-1 until end of turn. Whenever a creature dies this turn, each creature other than Massacre Girl gets -1/-1 until end of turn.",
    )],
    delayed: &[triggered(
        triggers::CREATURE_DIES,
        effects::other_creatures_get::<-1, -1>,
        "Whenever a creature dies this turn, each creature other than Massacre Girl gets -1/-1 until end of turn.",
    )],
    ..oracle::MASSACRE_GIRL
};
