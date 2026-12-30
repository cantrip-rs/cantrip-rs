use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Nonblack creatures get -1/-1 until end of turn." (CR 611.2c, 105.2): the creatures on the battlefield as it resolves that
/// are not black, whoever controls them; a colorless creature is nonblack too. Black is a word of this card's own text (CR 612.2).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_creatures_where(g, item.object, |q, id| !q.chars(id).colors.has(q.words(item.object).color(Color::Black)), -1, -1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::FESTERGLOOM };
