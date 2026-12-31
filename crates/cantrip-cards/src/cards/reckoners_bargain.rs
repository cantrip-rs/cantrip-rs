use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "You gain life equal to the sacrificed permanent's mana value. Draw two cards." (CR 202.3, 608.2h, 608.2c): the mana
/// value as the permanent last existed on the battlefield, where an {X} counts as 0 (CR 202.3e).
fn bargain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mana_value = history::sacrificed_creatures_mana_value(g, item.object) as i32;
    effects::gain_life(g, item, mana_value)?;
    g.end_sentence();
    effects::draw(g, item, 2)
}

/// "As an additional cost to cast this spell, sacrifice an artifact or creature." (CR 118.8, 601.2h).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], bargain),
    additional_cost: Some(Cost::sacrifice(1, targets::filters::artifact_or_creature)),
    ..oracle::RECKONERS_BARGAIN
};
