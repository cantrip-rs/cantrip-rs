use cantrip_api::*;
use cantrip_mechanics::{choose, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell that targets only a single creature you control" (CR 603.2, 115.1).
fn spell_aimed_at_only_one_creature_you_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (spell, player, only) = triggers::spell_cast_targeting_only_one_permanent(q, event)?;
    let fires = player == me.controller && q.chars(only).is(CardType::Creature) && q.controller(only) == me.controller;
    fires.then_some(Target::Object(spell)).and_then(Fired::about)
}

fn create_a_red_soldier_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER_RED_HASTE, 1)?;
    Ok(())
}

/// "Create a 1/1 red Soldier creature token with haste, then copy that spell. The copy targets that token." (CR 608.2c, 707.10): there
/// is one copy, so if a replacement effect made more tokens than one the controller says which it targets; none if the spell
/// couldn't target it.
fn create_a_soldier_and_copy_the_spell_for_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let created = tokens::create(g, item.controller, &tokens::SOLDIER_RED_HASTE, 1)?;
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let created = created.into_iter().map(Target::Object).collect();
    if let Some(token) = choose::one_target(g, item.controller, item.object, created, "target of the copy")? {
        g.copy_spell_targeting(spell, item.controller, token)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, create_a_red_soldier_with_haste, "When this enchantment enters, create a 1/1 red Soldier creature token with haste."),
        triggered(
            when_asked(EventMask::SPELL_CAST, spell_aimed_at_only_one_creature_you_control),
            create_a_soldier_and_copy_the_spell_for_it,
            "Whenever you cast a spell that targets only a single creature you control, create a 1/1 red Soldier creature token with haste, then copy that spell. The copy targets that token.",
        ),
    ],
    ..oracle::FRONTLINE_HEROISM
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_RED_HASTE];
