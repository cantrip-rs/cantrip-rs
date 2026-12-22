use cantrip_api::*;
use cantrip_mechanics::{delayed, exert, targets};
use cantrip_oracle as oracle;

/// "When you do, create a tapped and attacking token that's a copy of target creature you control. Sacrifice the token at the
/// beginning of the next end step." The controller chooses what it attacks (CR 508.4); the sacrifice is a delayed ability
/// about the token (CR 603.7).
fn create_attacking_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(original) = targets::object(g, item, 0) else { return Ok(()) };
    let made = g.create_token_copies_attacking(g.copiable_values(original), item.controller, 1, true, None)?;
    delayed::at_next_end_step_about(g, item, 0, &made);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        create_attacking_copy,
        "You may exert this creature as it attacks. When you do, create a tapped and attacking token that's a copy of target creature you control. Sacrifice the token at the beginning of the next end step.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    delayed: &[delayed_trigger(delayed::sacrifice_created, "Sacrifice the token at the beginning of the next end step.")],
    ..oracle::SANDSTORM_CRASHER
};
