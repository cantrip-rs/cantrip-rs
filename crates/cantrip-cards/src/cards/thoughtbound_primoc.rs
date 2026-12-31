use cantrip_api::*;
use cantrip_mechanics::{players, triggers};
use cantrip_oracle as oracle;

/// How many Wizards the player controls on the battlefield, the word read through the words of `source` (CR 612).
fn wizards_controlled(q: &dyn Query, source: ObjectId, player: PlayerId) -> i64 {
    let wizard = q.words(source).subtype(Subtype::Wizard);
    q.permanents_of(player).into_iter().filter(|&id| q.chars(id).has_subtype(wizard)).count() as i64
}

/// The one player who controls more Wizards than each other player.
fn most_wizards(q: &dyn Query, source: ObjectId) -> Option<PlayerId> {
    players::with_more_than_each_other(q, |p| wizards_controlled(q, source, p))
}

/// The intervening condition is checked both when the ability triggers and as it resolves (CR 603.4).
fn has_most_wizards(q: &dyn Query, asker: &Asker) -> bool {
    most_wizards(q, asker.source).is_some()
}

/// The player who controls the most Wizards gains control indefinitely (CR 611.2a).
fn gain_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // The intervening condition was just rechecked (CR 603.4): with no unique leader, nothing happens.
    let Some(leader) = most_wizards(g, item.object) else { return Ok(()) };
    g.gain_control(item.object, item.object, leader, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            gain_control,
            "At the beginning of your upkeep, if a player controls more Wizards than each other player, the player who controls the most Wizards gains control of this creature.",
        )
        .condition(has_most_wizards),
    ],
    ..oracle::THOUGHTBOUND_PRIMOC
};
