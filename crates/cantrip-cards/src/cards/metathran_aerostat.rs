use cantrip_api::*;
use cantrip_mechanics::{effects, hand};
use cantrip_oracle as oracle;

/// "You may put a creature card with mana value X from your hand onto the battlefield. If you do, return this creature to its
/// owner's hand" (CR 608.2c): X is the value announced on activation. The creature is judged as a card in the hand (CR 107.3g),
/// and this creature returns only when a creature card was put.
fn put_creature_of_mana_value_x_then_return_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(item.x);
    let put = hand::may_put_onto_battlefield_judged(g, item.controller, item.object, |g, c| {
        g.chars(c).is(CardType::Creature) && g.mana_value(c) == x
    })?;
    if put.is_some() {
        effects::return_this_to_hand(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{U}"),
        put_creature_of_mana_value_x_then_return_this,
        "{X}{U}: You may put a creature card with mana value X from your hand onto the battlefield. If you do, return this creature to its owner's hand.",
    )],
    ..oracle::METATHRAN_AEROSTAT
};
