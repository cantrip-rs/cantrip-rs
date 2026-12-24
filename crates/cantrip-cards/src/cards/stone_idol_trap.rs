use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, delayed, tokens};
use cantrip_oracle as oracle;

/// "Create a 6/12 colorless Construct artifact creature token with trample" (CR 111.1), then a delayed ability about exactly that
/// token (CR 603.7c) exiles it at the beginning of your next end step: made during your own end step, the one of your next turn.
fn create_construct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &tokens::CONSTRUCT_6_12_TRAMPLE, 1)?;
    delayed::at_your_next_end_step_about(g, item, 0, &made);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_construct),
    own_cost_changes: &[cost_reduction::for_each_attacking_creature],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of your next end step.")],
    ..oracle::STONE_IDOL_TRAP
};

pub static EXTRA: &[&CardDef] = &[&tokens::CONSTRUCT_6_12_TRAMPLE];
