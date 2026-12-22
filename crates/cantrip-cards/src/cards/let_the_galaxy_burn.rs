use cantrip_api::*;
use cantrip_mechanics::{history, triggers};
use cantrip_oracle as oracle;

/// "Let the Galaxy Burn deals X plus 2 damage to each creature that didn't enter this turn" (CR 608.2c): the creatures are
/// those on the battlefield as it resolves, and a creature that entered this turn is judged then, as the object it is (CR
/// 400.7). X is announced with the spell (CR 107.3a), and the damage is dealt to all of them together.
fn damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = item.x as u32 + 2;
    let hits: Vec<(ObjectId, Target, u32)> = {
        let q: &dyn Query = g;
        q.state()
            .battlefield()
            .iter()
            .copied()
            .filter(|&id| q.chars(id).is(CardType::Creature) && !history::entered_this_turn(q.history(), id))
            .map(|id| (item.object, Target::Object(id), n))
            .collect()
    };
    g.damage_together(&hits);
    Ok(())
}

/// Cascade (CR 702.85a) reads the mana value of this spell on the stack, X included (CR 202.3e), in `triggers::CASCADE`.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    spell: spell(&[], damage),
    ..oracle::LET_THE_GALAXY_BURN
};
