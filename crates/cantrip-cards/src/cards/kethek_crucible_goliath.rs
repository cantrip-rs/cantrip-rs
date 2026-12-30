use cantrip_api::*;
use cantrip_mechanics::{effects, history, library, select, triggers};
use cantrip_oracle as oracle;

/// "You may sacrifice another creature. If you do, reveal cards from the top of your library until you reveal a nonlegendary
/// creature card with lesser mana value, put it onto the battlefield, then put the rest on the bottom of your library in a
/// random order" (CR 608.2c-d, 701.21a, 701.20a, 401.4): the sacrificed creature's mana value is as it last existed on the
/// battlefield (CR 608.2h). With no such card the whole library is revealed and put back in a random order.
fn sacrifice_then_reveal_a_lesser_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::another_creature_permanents(select::up_to(1));
    let Some(&sacrificed) = effects::may_sacrifice(g, item.controller, item.object, rule)?.objects().first() else { return Ok(()) };
    g.end_sentence();
    let below = history::mana_value_of_sacrificed_permanent(g, sacrificed);
    let (found, rest) = library::reveal_until(g, item.controller, &|q, card| {
        let chars = q.chars(card);
        chars.is(CardType::Creature) && !chars.supertypes.legendary && q.mana_value(card) < below
    });
    if let Some(card) = found {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    library::rest_to_bottom_in_random_order(g, item.controller, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        sacrifice_then_reveal_a_lesser_creature,
        "At the beginning of your end step, you may sacrifice another creature. If you do, reveal cards from the top of your library until you reveal a nonlegendary creature card with lesser mana value, put it onto the battlefield, then put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::KETHEK_CRUCIBLE_GOLIATH
};
