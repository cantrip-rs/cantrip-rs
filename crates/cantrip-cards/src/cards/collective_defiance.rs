use cantrip_api::*;
use cantrip_mechanics::{effects, escalate, targets};
use cantrip_oracle as oracle;

/// "Target player discards all the cards in their hand, then draws that many cards" (CR 701.9a, 121.1).
fn target_player_discards_hand_then_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    effects::player_discards_hand_then_draws_that_many(g, player);
    Ok(())
}

/// Escalate (CR 702.120): {1} for each mode chosen beyond the first.
const MODES: &[ModeDef] = &[
    mode(target_player_discards_hand_then_draws, "Target player discards all the cards in their hand, then draws that many cards.")
        .targets(&[targets::PLAYER]),
    mode(effects::damage_first_target::<4>, "Collective Defiance deals 4 damage to target creature.").targets(&[targets::CREATURE]),
    mode(effects::damage_first_target::<3>, "Collective Defiance deals 3 damage to target opponent or planeswalker.")
        .targets(&[targets::OPPONENT_OR_PLANESWALKER]),
];

static MODAL: ModalDef = escalate::modal(MODES, Cost::mana(mana("{1}")));

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::COLLECTIVE_DEFIANCE };
