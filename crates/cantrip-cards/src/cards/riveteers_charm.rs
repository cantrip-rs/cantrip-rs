use cantrip_api::*;
use cantrip_mechanics::{effects, library, sacrifice_one_of, targets};
use cantrip_oracle as oracle;

/// "Target opponent sacrifices a creature or planeswalker they control with the greatest mana value among creatures and
/// planeswalkers they control." One group of both, judged as this resolves; a tie is the opponent's choice (the ruling, CR
/// 701.21a).
fn sacrifice_a_greatest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let tied = effects::greatest_mana_value_creature_or_planeswalker(g, opponent);
    sacrifice_one_of(g, opponent, item.object, 1, tied)?;
    Ok(())
}

/// "Exile the top three cards of your library. Until your next end step, you may play those cards." (CR 305.1, 500.4)
fn exile_three_to_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_play_until_your_next_end_step(g, item.controller, 3);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(sacrifice_a_greatest, "Target opponent sacrifices a creature or planeswalker they control with the greatest mana value among creatures and planeswalkers they control.")
        .targets(&[targets::OPPONENT]),
    mode(exile_three_to_play, "Exile the top three cards of your library. Until your next end step, you may play those cards."),
    mode(effects::exile_first_target_players_graveyard, "Exile target player's graveyard.").targets(&[targets::PLAYER]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::RIVETEERS_CHARM };
