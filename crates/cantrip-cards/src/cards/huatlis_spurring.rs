use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "If you control a Huatli planeswalker" (CR 109.2, 205.3j): any planeswalker with the type Huatli, the type read through text changes.
fn you_control_a_huatli_planeswalker(q: &dyn Query, source: ObjectId, you: PlayerId) -> bool {
    let huatli = q.words(source).subtype(Subtype::Huatli);
    q.permanents_of(you).into_iter().any(|id| {
        let chars = q.chars(id);
        chars.has_subtype(huatli) && chars.is(CardType::Planeswalker)
    })
}

/// "Target creature gets +2/+0 until end of turn. If you control a Huatli planeswalker, that creature gets +4/+0 until end of turn
/// instead." (CR 611.2a, 608.2c): asked as the spell resolves; either way it is one pump.
fn pump_by_huatli(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let power = if you_control_a_huatli_planeswalker(g, item.object, item.controller) { 4 } else { 2 };
    pump(g, item.object, creature, power, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], pump_by_huatli), ..oracle::HUATLIS_SPURRING };
