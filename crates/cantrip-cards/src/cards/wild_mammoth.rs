use cantrip_api::*;
use cantrip_mechanics::{players, triggers};
use cantrip_oracle as oracle;

/// How many creatures the player controls on the battlefield.
fn creatures_controlled(q: &dyn Query, player: PlayerId) -> i64 {
    q.permanents_of(player).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).count() as i64
}

/// The one player who controls more creatures than each other player.
fn most_creatures(q: &dyn Query) -> Option<PlayerId> {
    players::with_more_than_each_other(q, |p| creatures_controlled(q, p))
}

/// The intervening condition is checked both when the ability triggers and as it resolves (CR 603.4).
fn has_most_creatures(q: &dyn Query, _: &Asker) -> bool {
    most_creatures(q).is_some()
}

/// The player who controls the most creatures gains control indefinitely (CR 611.2a).
fn gain_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // The intervening condition was just rechecked (CR 603.4): with no unique leader, nothing happens.
    let Some(leader) = most_creatures(g) else { return Ok(()) };
    g.gain_control(item.object, item.object, leader, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            gain_control,
            "At the beginning of your upkeep, if a player controls more creatures than each other player, the player who controls the most creatures gains control of this creature.",
        )
        .condition(has_most_creatures),
    ],
    ..oracle::WILD_MAMMOTH
};
