use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Target attacking Vampire that isn't a Demon" (CR 115.1, 506.4): both subtypes read through the words of Clavileño's text
/// (CR 612.2).
fn attacking_non_demon_vampire(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_attacking(id) && {
        let c = q.chars(id);
        let words = q.words(asker.source);
        c.has_subtype(words.subtype(Subtype::Vampire)) && !c.has_subtype(words.subtype(Subtype::Demon))
    })
}

/// "[It] becomes a Demon in addition to its other types. It gains [the death trigger]" (CR 205.1b, 611.2a, 613.1d, 613.1f): two
/// sentences, two continuous effects with no duration, the added type first.
fn bless(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(vampire) = cantrip_mechanics::targets::object(g, item, 0) else { return Ok(()) };
    let demon = g.words(item.object).subtype(Subtype::Demon);
    g.add_effect(item.object, vampire, EffectKind::AddSubtype(demon), Duration::Indefinite);
    g.end_sentence();
    g.add_effect(item.object, vampire, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::Indefinite);
    Ok(())
}

/// "Draw a card and create a tapped 4/3 white and black Vampire Demon creature token with flying." (CR 121.1, 111.1, 110.5b)
fn draw_and_create_a_tapped_vampire_demon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    tokens::create_tapped(g, item.controller, &tokens::VAMPIRE_DEMON, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        bless,
        "Whenever you attack, target attacking Vampire that isn't a Demon becomes a Demon in addition to its other types. It gains \"When this creature dies, draw a card and create a tapped 4/3 white and black Vampire Demon creature token with flying.\"",
    )
    .targets(&[target(attacking_non_demon_vampire)])],
    delayed: &[triggered(
        triggers::THIS_DIES,
        draw_and_create_a_tapped_vampire_demon,
        "When this creature dies, draw a card and create a tapped 4/3 white and black Vampire Demon creature token with flying.",
    )],
    ..oracle::CLAVILE_O_FIRST_OF_THE_BLESSED
};

pub static EXTRA: &[&CardDef] = &[&tokens::VAMPIRE_DEMON];
