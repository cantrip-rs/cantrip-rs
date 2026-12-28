use cantrip_api::*;
use cantrip_mechanics::shuffle_hands_and_graveyards_in_and_draw_seven;
use cantrip_oracle as oracle;

/// "Each player shuffles their hand and graveyard into their library, then draws seven cards" (CR 101.4, 701.24). "Exile Time
/// Reversal.": the spell is still on the stack as its last sentence is followed, so it was not shuffled in and never reaches
/// the graveyard (CR 608.2n).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    shuffle_hands_and_graveyards_in_and_draw_seven(g, &players);
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::TIME_REVERSAL };
