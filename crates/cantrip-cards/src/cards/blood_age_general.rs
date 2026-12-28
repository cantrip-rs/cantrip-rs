use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Attacking Spirits get +1/+0 until end of turn" (CR 611.2c): the creatures that are Spirits and attacking as the ability resolves,
/// whoever controls them. The type is read through the words of this card's text (CR 612.2).
fn attacking_spirits_get_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spirit = g.words(item.object).subtype(Subtype::Spirit);
    effects::pump_creatures_where(g, item.object, |q, id| q.is_attacking(id) && q.chars(id).has_subtype(spirit), 1, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, attacking_spirits_get_plus_one, "{T}: Attacking Spirits get +1/+0 until end of turn.")],
    ..oracle::BLOOD_AGE_GENERAL
};
