use cantrip_api::*;
use cantrip_mechanics::{countered_unless_paid, targets};
use cantrip_oracle as oracle;

/// "{T}: Counter target spell unless its controller pays {1} and 1 life." (CR 602.2, 118.12, 701.6a): the spell's controller may
/// pay both, in one payment, and the spell is countered if they don't. The payment itself refuses a player whose life total can't
/// cover it (CR 119.4).
fn counter_unless_pays_one_and_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let payer = g.controller(spell);
    let paid = g.may_pay_worded(g.item_asker(item, payer), spell, Cost::mana(generic(1)).plus_life(1), countered_unless_paid(Target::Object(spell)))?;
    if !paid {
        g.counter(spell);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, counter_unless_pays_one_and_life, "{T}: Counter target spell unless its controller pays {1} and 1 life.")
        .targets(&[targets::SPELL])],
    ..oracle::MUNDUNGU
};
