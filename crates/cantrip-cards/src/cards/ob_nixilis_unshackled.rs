use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent searches their library, that player sacrifices a creature of their choice and loses 10 life" (CR
/// 701.21a): "that player" is the trigger's subject, who chooses the creature when they control more than one, and loses the life either way.
fn sacrifice_and_lose_ten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature))?;
    g.lose_life(player, 10);
    Ok(())
}

/// "Whenever another creature dies, put a +1/+1 counter on Ob Nixilis."
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::AN_OPPONENT_SEARCHES_THEIR_LIBRARY,
            sacrifice_and_lose_ten,
            "Whenever an opponent searches their library, that player sacrifices a creature of their choice and loses 10 life.",
        ),
        triggered(triggers::ANOTHER_CREATURE_DIES, grow, "Whenever another creature dies, put a +1/+1 counter on Ob Nixilis."),
    ],
    ..oracle::OB_NIXILIS_UNSHACKLED
};
