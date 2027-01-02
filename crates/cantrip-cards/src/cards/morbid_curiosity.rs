use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Draw cards equal to the mana value of the sacrificed permanent." (CR 608.2h, 202.3): as it last existed; X in its cost is 0
/// (the ruling), and a copy of this spell reads the original's (the ruling).
fn draw_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mana_value = history::sacrificed_creatures_mana_value(g, item.object);
    effects::draw(g, item, mana_value)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_its_mana_value),
    // As an additional cost to cast this spell, sacrifice an artifact or creature (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::artifact_or_creature)),
    ..oracle::MORBID_CURIOSITY
};
