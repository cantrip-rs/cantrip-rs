use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers};
use cantrip_oracle as oracle;

/// "When you cast this spell, any player may sacrifice a creature of their choice. If a player does, counter Brain Gorgers." (CR
/// 701.21a, 608.2c-d): each player in turn order from the active player (CR 101.4) sacrifices a creature they control or
/// declines, knowing what those before them did. The spell is countered as soon as one does, and the players after that one
/// are still asked (the ruling, 2007-02-01), with nothing left for them to counter.
fn any_player_may_sacrifice_to_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::any_player_may(
        g,
        item,
        |g, player| Ok(!effects::may_sacrifice(g, player, item.object, select::creature_permanents(select::up_to(1)))?.is_empty()),
        |g, item| {
            g.counter(item.object);
            Ok(())
        },
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        any_player_may_sacrifice_to_counter,
        "When you cast this spell, any player may sacrifice a creature of their choice. If a player does, counter Brain Gorgers.",
    )],
    madness: Some(mana("{1}{B}")),
    ..oracle::BRAIN_GORGERS
};
