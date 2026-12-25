use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "It becomes an Illusion creature with power and toughness each equal to that spell's mana value" (CR 202.3, 608.2h): read as the
/// ability resolves, of the spell as it last was on the stack if it has left it, the X chosen for it counted (CR 202.3e).
fn becomes_an_illusion_the_size_of_that_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let value = g.mana_value(spell) as i32;
    becomes_creature_for_good(g, item, &CreatureForm::new(value, value, &[Subtype::Illusion]))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell_about_it),
        becomes_an_illusion_the_size_of_that_spell,
        "When an opponent casts a spell, if this permanent is an enchantment, it becomes an Illusion creature with power and toughness each equal to that spell's mana value.",
    )
    .condition(this_is_an_enchantment)],
    ..oracle::VEILED_SENTRY
};
