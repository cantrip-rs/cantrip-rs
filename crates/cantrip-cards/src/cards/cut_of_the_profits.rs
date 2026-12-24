use cantrip_api::*;
use cantrip_mechanics::{casualty, effects};
use cantrip_oracle as oracle;

/// "You draw X cards and you lose X life" (CR 107.3, 121.1, 119.3): X is the value announced for the spell, copied with it when
/// casualty copies the spell (CR 707.2). The life is lost after the cards are drawn; a sorcery with X of 0 does neither.
fn draw_x_cards_and_lose_x_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, item.x)?;
    g.lose_life(item.controller, item.x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_x_cards_and_lose_x_life),
    optional_cost: Some(casualty::optional::<3>()),
    labels: &["Cast without casualty", "Casualty 3: sacrifice a creature with power 3 or greater"],
    abilities: &[casualty::trigger("Casualty 3 (As you cast this spell, you may sacrifice a creature with power 3 or greater. When you do, copy this spell.)")],
    ..oracle::CUT_OF_THE_PROFITS
};
