use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell, counter that spell. Create a number of 1/1 blue Merfolk creature tokens equal to the
/// amount of mana spent to cast that spell." (CR 603.2, 601.2h, 701.6, 111.1): one trigger, resolved as one: the number is read
/// from the spell's own payment before it is countered, so a free spell gives none, and a spell that cannot be countered (CR
/// 101.2, 701.6) is still countered for nothing and its tokens are still made. The spell is the trigger's subject.
fn counter_that_spell_and_make_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let count = g.obj(spell).spent.total();
    g.counter(spell);
    tokens::create(g, item.controller, &tokens::MERFOLK, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::noncreature_spell_you_cast_about_it),
        counter_that_spell_and_make_tokens,
        "Whenever you cast a noncreature spell, counter that spell. Create a number of 1/1 blue Merfolk creature tokens equal to the amount of mana spent to cast that spell.",
    )],
    ..oracle::GRANDMOTHER_GOBY
};

pub static EXTRA: &[&CardDef] = &[&tokens::MERFOLK];
