use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target creature spell. Draw cards equal to that spell's mana value." (CR 701.6a, 202.3, 121.1): the mana value it has on the
/// stack, where an {X} counts (CR 202.3e, 608.2h); the cards are drawn also when the spell can't be countered. With its one target
/// gone the spell doesn't resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let mana_value = g.mana_value(spell);
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    effects::draw(g, item, mana_value)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_SPELL], effect), ..oracle::OVERWHELMING_INTELLECT };
