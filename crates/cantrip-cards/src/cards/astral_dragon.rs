use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Create two tokens that are copies of target noncreature permanent, except they're 3/3 Dragon creatures in addition to their other
/// types, and they have flying" (CR 707.2, 707.9a-b): the size, the types and flying are part of the tokens' copiable values. Both are
/// created at once. An Aura that is a creature can't be attached (CR 303.4d), so a copy of an Aura is never made (CR 303.4g, the ruling).
fn project_image(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    let values = g.copiable_values(permanent).sized(3, 3).with_subtype(dragon).with_type(CardType::Creature).with_keyword(Keyword::Flying);
    g.create_token_copies_of(values, item.controller, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        project_image,
        "Project Image \u{2014} When this creature enters, create two tokens that are copies of target noncreature permanent, except they're 3/3 Dragon creatures in addition to their other types, and they have flying.",
    )
    .targets(&[targets::NONCREATURE_PERMANENT])],
    ..oracle::ASTRAL_DRAGON
};
