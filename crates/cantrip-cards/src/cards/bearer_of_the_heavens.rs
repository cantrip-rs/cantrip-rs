use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of the next end step" (CR 603.7a): the trigger sets up the delayed ability, which outlives this creature. A
/// creature that dies during an end step waits for the next turn's (CR 603.7b, 513.2).
fn destroy_everything_at_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::at_next_end_step(g, item, 0, Target::None);
    Ok(())
}

/// "Destroy all permanents" (CR 701.8a, 110.1): everything on the battlefield as the delayed ability resolves, lands and tokens too,
/// whoever controls it, at once.
fn destroy_all_permanents(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let permanents = g.state().battlefield().to_vec();
    g.destroy_all(&permanents);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        destroy_everything_at_next_end_step,
        "When this creature dies, destroy all permanents at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(destroy_all_permanents, "destroy all permanents at the beginning of the next end step.")],
    ..oracle::BEARER_OF_THE_HEAVENS
};
