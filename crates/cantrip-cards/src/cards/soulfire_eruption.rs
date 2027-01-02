use cantrip_api::*;
use cantrip_mechanics::{choose, library, targets};
use cantrip_oracle as oracle;

/// "Choose any number of target creatures, planeswalkers, and/or players. For each of them, exile the top card of your library,
/// then Soulfire Eruption deals damage equal to that card's mana value to that permanent or player. You may play the exiled cards
/// until the end of your next turn." The targets still legal (CR 608.2b) are taken one at a time, each player's group (the player
/// and what they control) in turn order from the active player, the caster choosing the order within a group, after seeing the
/// cards exiled so far (the ruling 2020-11-10). An empty library exiles nothing and deals 0.
fn eruption(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen: Vec<(PlayerId, Target)> = (0..item.target_count as usize)
        .filter(|&slot| g.target_legal(item, slot))
        .filter_map(|slot| {
            let target = g.state().target(item, slot);
            let player = match target {
                Target::Player(player) => Some(player),
                _ => target.object().map(|permanent| g.controller(permanent)),
            };
            player.map(|player| (player, target))
        })
        .collect();
    let order: Vec<PlayerId> = g.state().apnap().collect();
    for player in order {
        let mut group: Vec<Target> = chosen.iter().filter(|(of, _)| *of == player).map(|&(_, target)| target).collect();
        while let Some(&first) = group.first() {
            // A choice only where there are two or more to choose between.
            let next = match group.len() {
                1 => first,
                _ => choose::one_target(g, you, item.object, group.clone(), "Choose what Soulfire Eruption deals damage to next")?.unwrap_or(first),
            };
            group.retain(|&target| target != next);
            let exiled = library::exile_top_play_until_end_of_next_turn(g, you, 1);
            g.end_sentence();
            let amount = exiled.first().map_or(0, |&card| g.mana_value(card));
            g.damage(item.object, next, amount);
            g.end_sentence();
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_PLANESWALKER_OR_PLAYER.between(0, TargetSpec::ANY_NUMBER)], eruption),
    ..oracle::SOULFIRE_ERUPTION
};
