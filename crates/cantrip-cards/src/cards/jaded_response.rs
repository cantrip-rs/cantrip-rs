use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Counter target spell if it shares a color with a creature you control." (CR 701.6a, 105.2): any spell is a legal target, and the
/// colors are compared only as this resolves (the ruling), as the layers have both then; a colorless spell shares none (CR 105.2c).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let colors = g.chars(spell).colors;
    let shares_one = |id: ObjectId| {
        let permanent = g.chars(id);
        permanent.is(CardType::Creature) && permanent.colors.intersects(colors)
    };
    if g.permanents_of(item.controller).into_iter().any(shares_one) {
        g.counter(spell);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::JADED_RESPONSE };
