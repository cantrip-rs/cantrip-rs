use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. / Fateful hour — If you have 5 or less life, draw a card." (CR 701.6a, 207.2c, 121.1): the life total is read
/// after the counter, and the card is drawn also when the spell can't be countered (the ruling); with its one target gone the spell
/// doesn't resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    if g.state().player(item.controller).life <= 5 {
        effects::draw_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::SPELL_SNUFF };
