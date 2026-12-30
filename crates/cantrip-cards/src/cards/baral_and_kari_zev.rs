use cantrip_api::*;
use cantrip_mechanics::{choose, haste_until_end_of_turn, tokens, triggers};
use cantrip_oracle as oracle;

/// First Mate Ragavan, a legendary 2/1 red Monkey Pirate creature token (CR 111.4, 205.4a).
pub static FIRST_MATE_RAGAVAN: CardDef = CardDef {
    name: "First Mate Ragavan",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Monkey, Subtype::Pirate]),
    power: Some(2),
    toughness: Some(1),
    ..CardDef::BLANK
};

/// "You may cast a spell with lesser mana value that shares a card type with it from your hand without paying its mana cost" (CR 608.2g,
/// 118.9, 205.2a, 202.3e): lesser than the mana value of the spell that set this off, and of one of its card types, as that spell is on
/// the stack or last was there (CR 608.2h). Each way to cast a card is judged as the spell it would be (CR 601.3e). "If you don't",
/// whether nothing was chosen or the cast was given up (CR 734.1), First Mate Ragavan is created, and "it" gains haste.
fn cast_a_lesser_spell_or_create_ragavan(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(first) = item.subject.object() else { return Ok(()) };
    let (types, limit) = (g.chars(first).types, g.mana_value(first));
    let cast = choose::may_cast_from_hand_free_spell(g, you, item.object, "spell with lesser mana value that shares a card type", |g, card, way| {
        let spell = g.chars_as_cast(card, way.way, you);
        way.mana_value < limit && types.iter().any(|t| spell.is(t))
    })?;
    if cast.is_some() {
        return Ok(());
    }
    g.end_sentence();
    let made = tokens::create(g, you, &FIRST_MATE_RAGAVAN, 1)?;
    g.end_sentence();
    instruction(g, |g| {
        for token in made {
            haste_until_end_of_turn(g, item.object, token);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_FIRST_INSTANT_OR_SORCERY,
        cast_a_lesser_spell_or_create_ragavan,
        "Whenever you cast your first instant or sorcery spell each turn, you may cast a spell with lesser mana value that shares a card type with it from your hand without paying its mana cost. If you don't, create First Mate Ragavan, a legendary 2/1 red Monkey Pirate creature token. It gains haste until end of turn.",
    )],
    ..oracle::BARAL_AND_KARI_ZEV
};

pub static EXTRA: &[&CardDef] = &[&FIRST_MATE_RAGAVAN];
