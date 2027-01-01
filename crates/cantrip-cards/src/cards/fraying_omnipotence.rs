use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, choose_from_hand, effects, half_chosen_to_sacrifice, players};
use cantrip_oracle as oracle;

/// "Each player loses half their life, then discards half the cards in their hand, then sacrifices half the creatures they
/// control of their choice. Round up each time." (CR 608.2c, 101.4, 107.1a) Each half is of what the player has when that step
/// begins. In each step the players choose in turn order from the active player, each knowing what was chosen before, and
/// everything chosen is carried out at once.
fn fraying_omnipotence(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| players::reached(g, p)).collect();
    effects::each_loses_half_their_life(g, &players);
    g.end_sentence();
    let mut discarding = Vec::new();
    players::each_in_turn(g, &players, |g, player| {
        let half = cards_in_hand(g, player).div_ceil(2) as u32;
        discarding.extend(choose_from_hand(g, player, item.object, half)?);
        Ok(())
    })?;
    g.discard_together(&discarding);
    g.end_sentence();
    let mut sacrificing = Vec::new();
    players::each_in_turn(g, &players, |g, player| {
        let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        let chosen = half_chosen_to_sacrifice(g, player, item.object, creatures, true)?;
        sacrificing.extend(chosen.into_iter().map(|id| (player, id)));
        Ok(())
    })?;
    g.sacrifice_each(&sacrificing);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], fraying_omnipotence), ..oracle::FRAYING_OMNIPOTENCE };
