use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw a card for each different mana value among nonland cards in your graveyard." (CR 202.3, 121.1): each mana value is counted
/// once however many cards share it. Lands are never counted. The spell is not in the graveyard as it resolves, so it is not counted.
fn draw_for_each_different_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut values: Vec<u32> = Vec::new();
    for id in g.graveyard_of(item.controller) {
        let value = g.mana_value(id);
        if !g.chars(id).is(CardType::Land) && !values.contains(&value) {
            values.push(value);
        }
    }
    effects::draw(g, item, values.len() as u32)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_for_each_different_mana_value), ..oracle::SUDDEN_INSIGHT };
