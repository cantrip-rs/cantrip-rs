use cantrip_api::*;
use cantrip_mechanics::{effects, library, statics, top_of_library, triggers};
use cantrip_oracle as oracle;

/// Whether the revealed card is a creature card that shares a creature type (CR 205.3m) with a creature `you` control, both
/// read through the layers as they are as the ability resolves.
fn shares_a_type_with_a_creature_you_control(g: &dyn Game, you: PlayerId, card: ObjectId) -> bool {
    let chars = g.chars(card);
    chars.is(CardType::Creature)
        && g.state().battlefield().iter().any(|&id| {
            let c = g.chars(id);
            g.controller(id) == you && c.is(CardType::Creature) && statics::shares_creature_type(chars.subtypes, c.subtypes)
        })
}

/// "At the beginning of your upkeep, reveal the top card of your library. If it's a creature card that shares a creature type
/// with a creature you control, you may cast it without paying its mana cost. If you don't cast it, put it on the bottom of
/// your library." (CR 701.20a, 608.2g, 118.9, 401.4): the card is revealed whatever it is, and stays revealed while the
/// instructions about it go on - the cast and the bottom both name it - so every player sees it through them; an empty library
/// reveals nothing. The cast is made as the ability resolves, for nothing, only when the card is a creature card sharing a type
/// (a card that could not be cast at all is not asked about). Whatever was not cast - not a creature card sharing a type, a no,
/// a cast given up - goes to the bottom (the ruling); a cast card is a spell now, a new object (CR 400.7), no longer in the
/// library, which `rest_to_bottom_in_random_order` leaves alone.
fn reveal_and_may_cast_else_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.begin_effect_reveal(you, &[top]);
    if shares_a_type_with_a_creature_you_control(g, you, top) {
        effects::may_cast_without_paying(g, you, top)?;
    }
    library::rest_to_bottom_in_random_order(g, you, &[top]);
    g.end_effect_reveal(&[top]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        reveal_and_may_cast_else_bottom,
        "At the beginning of your upkeep, reveal the top card of your library. If it's a creature card that shares a creature type with a creature you control, you may cast it without paying its mana cost. If you don't cast it, put it on the bottom of your library.",
    )],
    ..oracle::DESCENDANTS_PATH
};
