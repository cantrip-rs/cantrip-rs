use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// Whether a creature is "an Insect, Rat, Spider, or Squirrel", each word read through the spell's own text (CR 612).
fn is_of_the_swarm(g: &dyn Game, item: &StackItem, id: ObjectId) -> bool {
    let words = g.words(item.object);
    [Subtype::Insect, Subtype::Rat, Subtype::Spider, Subtype::Squirrel].into_iter().any(|kind| g.chars(id).has_subtype(words.subtype(kind)))
}

/// "Create two 1/1 green Squirrel creature tokens. Then each creature that isn't an Insect, Rat, Spider, or Squirrel gets -1/-1
/// until end of turn for each creature you control that's an Insect, Rat, Spider, or Squirrel." (CR 608.2c, 608.2h, 611.2c): the
/// tokens come first and count; a creature of two of the types counts once; the number and the creatures affected are both
/// fixed as the second sentence is followed.
fn massacre(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SQUIRREL, 2)?;
    g.end_sentence();
    let count = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| g.controller(id) == item.controller && is_of_the_swarm(g, item, id))
        .count() as i32;
    effects::pump_creatures_where(g, item.object, |g, id| !is_of_the_swarm(g, item, id), -count, -count);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], massacre), ..oracle::SWARMYARD_MASSACRE };

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
