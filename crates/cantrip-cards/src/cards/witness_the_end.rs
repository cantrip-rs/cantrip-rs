use cantrip_api::*;
use cantrip_mechanics::{devoid, exile_chosen_from_hand, targets};
use cantrip_oracle as oracle;

/// "Target opponent exiles two cards from their hand and loses 2 life." The opponent chooses the two (CR 608.2d), all of
/// the hand if it has fewer; nothing happens if they are no longer a legal target as it resolves (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    exile_chosen_from_hand(g, opponent, item.object, 2)?;
    g.lose_life(opponent, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::OPPONENT], effect),
    ..oracle::WITNESS_THE_END
};
