use cantrip_api::*;
use cantrip_mechanics::{combat, hand};
use cantrip_oracle as oracle;

/// "You may put a green creature card from your hand onto the battlefield" (CR 608.2d), the color read through the words of this
/// ability's text (CR 612.2).
fn put_green_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let green = g.words(item.object).color(Color::Green);
    hand::may_put_onto_battlefield(g, item.controller, item.object, |c| c.is(CardType::Creature) && c.colors.has(green))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        put_green_creature,
        "{T}: You may put a green creature card from your hand onto the battlefield. Activate only during your turn, before attackers are declared.",
    )
    .condition(combat::during_your_turn_before_attackers)],
    ..oracle::NORWOOD_PRIESTESS
};
