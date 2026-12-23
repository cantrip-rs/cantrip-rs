use cantrip_api::*;
use cantrip_mechanics::{counter_target, targets, the_ring};
use cantrip_oracle as oracle;

/// "Counter target creature spell. If it was a legendary spell, the Ring tempts you." (CR 701.6, 205.4a, 701.54a): the spell is judged
/// as it was on the stack. Nothing asks whether it was countered, so a legendary spell that can't be countered has the Ring tempt
/// you too.
fn counter_and_a_legendary_spell_has_the_ring_tempt_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let legendary = targets::object(g, item, 0).is_some_and(|spell| g.chars(spell).supertypes.legendary);
    counter_target(g, item, 0);
    if legendary {
        the_ring::the_ring_tempts_you(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_SPELL], counter_and_a_legendary_spell_has_the_ring_tempt_you), ..oracle::GLORIOUS_GALE };
