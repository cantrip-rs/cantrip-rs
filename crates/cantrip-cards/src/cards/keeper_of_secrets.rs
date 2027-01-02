use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets, triggers};
use cantrip_oracle as oracle;

/// "Symphony of Pain — Whenever you cast a spell from anywhere other than your hand, this creature deals damage equal to that spell's
/// mana value to target opponent" (CR 603.2, 120.3, 202.3): the spell is the trigger's subject, and its mana value is read as it last
/// was (CR 608.2h), so an X counts as chosen (CR 202.3e).
fn damage_equal_to_that_spells_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let amount = g.mana_value(spell);
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
        damage_equal_to_that_spells_mana_value,
        "Symphony of Pain — Whenever you cast a spell from anywhere other than your hand, this creature deals damage equal to that spell's mana value to target opponent.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::KEEPER_OF_SECRETS
};
