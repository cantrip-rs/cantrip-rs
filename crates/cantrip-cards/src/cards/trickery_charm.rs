use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects, library, targets};
use cantrip_oracle as oracle;

/// "Target creature becomes the creature type of your choice until end of turn." (CR 205.1a, 608.2d, 611.2a): chosen as the
/// spell resolves, replacing the creature types it has.
fn becomes_the_type_of_your_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let chosen = chosen_type::creature_type_now(g, item.controller, item.object)?;
    g.add_effect(item.object, creature, EffectKind::SetCreatureType(chosen), Duration::EndOfTurn);
    Ok(())
}

/// "Look at the top four cards of your library, then put them back in any order." (CR 401.4).
fn look_at_your_top_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_put_back_in_any_order(g, item.controller, item.controller, item.object, 4)
}

static MODAL: ModalDef = modes(&[
    mode(effects::first_target_gains_flying, "Target creature gains flying until end of turn.").targets(&[targets::CREATURE]),
    mode(becomes_the_type_of_your_choice, "Target creature becomes the creature type of your choice until end of turn.")
        .targets(&[targets::CREATURE]),
    mode(look_at_your_top_four, "Look at the top four cards of your library, then put them back in any order."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::TRICKERY_CHARM };
