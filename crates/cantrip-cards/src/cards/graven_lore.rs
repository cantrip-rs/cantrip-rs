use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Scry X, where X is the amount of {S} spent to cast this spell, then draw three cards" (CR 701.22a-b, 107.4h, 121.1): with none
/// spent, as for a copy (CR 707.10), there is no scry.
fn scry_x_then_draw_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.history().mana_from_spent_to_cast(item.object, SourceKind::Snow);
    effects::scry(g, item, x as usize)?;
    effects::draw(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], scry_x_then_draw_three),
    ..oracle::GRAVEN_LORE
};
