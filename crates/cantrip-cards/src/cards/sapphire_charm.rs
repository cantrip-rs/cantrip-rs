use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player draws a card at the beginning of the next turn's upkeep." (CR 603.7): the draw is a delayed triggered ability
/// about the player targeted (`StackItem::subject`), whoever's turn is next.
fn draws_next_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.delayed_trigger(
            DelayedWhen::StepOfNextTurn { step: Step::Upkeep, of: None },
            item.object,
            item.controller,
            AbilityRef::delayed(item.ability.card, 0),
            Target::Player(player),
        );
    }
    Ok(())
}

fn that_player_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        g.draw(player, 1);
    }
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(draws_next_upkeep, "Target player draws a card at the beginning of the next turn's upkeep.").targets(&[targets::PLAYER]),
    mode(effects::first_target_gains_flying, "Target creature gains flying until end of turn.").targets(&[targets::CREATURE]),
    mode(effects::target_creature_phases_out, "Target creature an opponent controls phases out.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    delayed: &[delayed_trigger(that_player_draws, "Target player draws a card at the beginning of the next turn's upkeep.")],
    ..oracle::SAPPHIRE_CHARM
};
