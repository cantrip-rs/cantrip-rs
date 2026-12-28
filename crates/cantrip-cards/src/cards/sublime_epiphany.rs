use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, effects, targets};
use cantrip_oracle as oracle;

/// "Counter target activated or triggered ability" (CR 701.6): a mana ability is never on the stack (CR 605.3b).
fn counter_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_ability(g, item, 0);
    Ok(())
}

/// "Create a token that's a copy of target creature you control" (CR 707.2, 111.1). Whether the target is legal is checked
/// once, as the spell begins to resolve (CR 608.2b), so a creature this spell's earlier mode returned is still copied, with
/// its copiable values as it last existed on the battlefield (CR 608.2h; the card's ruling).
fn copy_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.state().checked_legal(item, 0) == Some(false) {
        return Ok(());
    }
    let Some(creature) = g.state().target(item, 0).object() else { return Ok(()) };
    g.create_token_copies(creature, item.controller, 1)?;
    Ok(())
}

/// "Choose one or more" (CR 700.2d): the chosen modes are performed in the order printed (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::counter_first_target, "Counter target spell.").targets(&[targets::SPELL]),
    mode(counter_ability, "Counter target activated or triggered ability.").targets(&[targets::ACTIVATED_OR_TRIGGERED_ABILITY]),
    mode(effects::return_first_target_to_hand, "Return target nonland permanent to its owner's hand.").targets(&[targets::NONLAND_PERMANENT]),
    mode(copy_creature, "Create a token that's a copy of target creature you control.").targets(&[targets::CREATURE_YOU_CONTROL]),
    mode(effects::first_target_player_draws::<1>, "Target player draws a card.").targets(&[targets::PLAYER]),
])
.choose(1, 5);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SUBLIME_EPIPHANY };
