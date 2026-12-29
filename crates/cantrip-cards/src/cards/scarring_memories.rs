use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "You control an attacking legendary creature" (CR 508.1, 205.4d), asked as the casting begins (CR 601.3b).
fn you_control_an_attacking_legendary_creature(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let chars = q.chars(id);
        q.is_attacking(id) && chars.supertypes.legendary && chars.is(CardType::Creature)
    })
}

/// "Target opponent sacrifices a creature of their choice, discards a card, and loses 3 life." (CR 608.2c): in that order, each
/// done as far as it can be.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    sacrifice_chosen(g, opponent, item.object, 1, |chars| chars.is(CardType::Creature))?;
    discard_chosen(g, opponent, item.object, 1)?;
    g.lose_life(opponent, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    flash_if: Some(you_control_an_attacking_legendary_creature),
    ..oracle::SCARRING_MEMORIES
};
