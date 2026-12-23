use cantrip_api::*;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

/// The mana value of the spell that triggered this, as it is on the stack (an {X} counting as the X announced, CR 202.3e);
/// the spell is the trigger's subject.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = g.mana_value(spell) as i32;
    pump(g, item.object, item.object, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_about_it),
        grow,
        "Whenever you cast a spell, this creature gets +X/+X until end of turn, where X is that spell's mana value.",
    )],
    ..oracle::MANAPLASM
};
