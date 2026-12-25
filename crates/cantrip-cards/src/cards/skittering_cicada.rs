use cantrip_api::*;
use cantrip_mechanics::{pump, trample_until_end_of_turn, triggers};
use cantrip_oracle as oracle;

/// "You may cast colorless spells as though they had flash" (CR 601.3b): a spell its controller casts that is colorless as it
/// is on the stack. Only its controller's spells qualify, never an opponent's.
fn colorless_spell_you_cast_by_you(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.chars(spell).colors.is_empty()
}

/// Until end of turn this creature gains trample and gets +X/+X, X being the cast colorless spell's mana value (CR 608.2h).
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = g.mana_value(spell) as i32;
    instruction(g, |g| {
        trample_until_end_of_turn(g, item.object, item.object);
        pump(g, item.object, item.object, x, x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::colorless_spell_you_cast_about),
        grow,
        "Whenever you cast a colorless spell, until end of turn, this creature gains trample and gets +X/+X, where X is that spell's mana value.",
    )],
    flash_rules: &[colorless_spell_you_cast_by_you],
    ..oracle::SKITTERING_CICADA
};
