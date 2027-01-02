use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. If {B} was spent to cast this spell, all creatures get -1/-1 until end of turn." (CR 601.2h, 608.2c): the
/// black mana is read from the spell as it resolves; nothing else happens if the land is gone (CR 608.2b).
fn destroy_and_shrink_if_black_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(_land) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    if g.obj(item.object).spent.get(Mana::B) > 0 {
        effects::all_creatures_get::<-1, -1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], destroy_and_shrink_if_black_spent),
    ..oracle::ROLLING_SPOIL
};
