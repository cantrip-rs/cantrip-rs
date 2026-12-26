use cantrip_api::*;
use cantrip_mechanics::{choose, players};
use cantrip_oracle as oracle;

/// "Each player separates all nontoken lands they control into two piles. For each player, one of their piles is chosen by one of
/// their opponents of their choice. Destroy all lands in the chosen piles. Tap all lands in the other piles." (CR 700.3, 101.4,
/// 608.2c-d): the players separate in turn order, each knowing the piles made before; then, in the same order, each says which
/// of their opponents chooses (asked with more than one) and that opponent chooses a pile, either possibly empty. All the chosen
/// piles are destroyed at once, then all the others are tapped at once.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mut piles: Vec<(PlayerId, Vec<ObjectId>, Vec<ObjectId>)> = Vec::new();
    players::each_in_turn(g, &everyone, |g, player| {
        let lands: Vec<ObjectId> =
            g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Land) && !g.obj(id).token).collect();
        let (first, second) = choose::separate(g, Some(player), item.object, lands)?;
        piles.push((player, first, second));
        Ok(())
    })?;
    let (mut destroyed, mut tapped): (Vec<ObjectId>, Vec<ObjectId>) = (Vec::new(), Vec::new());
    for (player, first, second) in piles {
        if first.is_empty() && second.is_empty() {
            continue;
        }
        let verb = "chooses which of your two piles of lands is destroyed; the other is tapped";
        let Some(chooser) = choose::an_opponent(g, player, item.object, verb, 0)? else { continue };
        let (chosen, other) = choose::pile(g, chooser, item.object, first, second)?;
        destroyed.extend(chosen);
        tapped.extend(other);
    }
    g.destroy_all(&destroyed);
    g.tap_together(&tapped);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BEND_OR_BREAK };
