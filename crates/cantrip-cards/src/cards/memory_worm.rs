use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, targets, triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND};
use cantrip_oracle as oracle;

/// "Paradox \u{2014} Whenever you cast a spell from anywhere other than your hand, this creature deals 2 damage to target player. That
/// player discards a card, then draws a card. Put a +1/+1 counter on this creature" (CR 120.3, 701.9a, 121.1, 122.1): "that player" is
/// the target, judged legal once, as the ability starts to resolve (CR 608.2b).
fn paradox(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.damage(item.object, Target::Player(player), 2);
    g.end_sentence();
    discard_chosen(g, player, item.object, 1)?;
    g.end_sentence();
    g.draw(player, 1);
    g.end_sentence();
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
        paradox,
        "Paradox \u{2014} Whenever you cast a spell from anywhere other than your hand, this creature deals 2 damage to target player. That player discards a card, then draws a card. Put a +1/+1 counter on this creature.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::MEMORY_WORM
};
