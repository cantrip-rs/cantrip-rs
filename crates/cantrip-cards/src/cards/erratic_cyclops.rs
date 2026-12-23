use cantrip_api::*;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

/// The mana value of the instant or sorcery spell that triggered this, as it is on the stack (an {X} counting as the X
/// announced, CR 202.3e); the spell is the trigger's subject.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = g.mana_value(spell) as i32;
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        grow,
        "Whenever you cast an instant or sorcery spell, this creature gets +X/+0 until end of turn, where X is that spell's mana value.",
    )],
    ..oracle::ERRATIC_CYCLOPS
};
