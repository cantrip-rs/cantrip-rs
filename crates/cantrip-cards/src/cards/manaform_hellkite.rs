use cantrip_api::*;
use cantrip_mechanics::{delayed, tokens, triggers};
use cantrip_oracle as oracle;

/// The 0/0 red Dragon Illusion creature token with flying and haste (CR 111.4): 0/0 here, its size given as it is made
/// (`tokens::create_sized`), so it is never a 0/0 for a moment. Manaform Hellkite makes it.
pub static DRAGON_ILLUSION_X_X: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Haste]),
    text: "Flying\nHaste",
    ..token!(Dragon Illusion)
};

/// "Whenever you cast a noncreature spell, create an X/X red Dragon Illusion creature token with flying and haste, where X is the
/// amount of mana spent to cast that spell." (CR 601.2h, 107.3a, 111.1): the spell is read from the trigger's subject, so X is the
/// mana really spent on it (any type, any part of its cost); a spell cast for no mana makes a 0/0 that dies at once (CR 704.5f).
/// The token is exiled at the next end step (CR 603.7), if it is still the token made (CR 400.7).
fn create_a_dragon_illusion_x_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = g.obj(spell).spent.total() as i32;
    let created = tokens::create_sized(g, item.object, item.controller, &DRAGON_ILLUSION_X_X, (x, x), 1)?;
    g.end_sentence();
    delayed::at_next_end_step_about(g, item, 0, &created);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONCREATURE_SPELL_YOU_CAST_ABOUT_IT,
        create_a_dragon_illusion_x_x,
        "Whenever you cast a noncreature spell, create an X/X red Dragon Illusion creature token with flying and haste, where X is the amount of mana spent to cast that spell. Exile that token at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile that token at the beginning of the next end step.")],
    ..oracle::MANAFORM_HELLKITE
};

pub static EXTRA: &[&CardDef] = &[&DRAGON_ILLUSION_X_X];
