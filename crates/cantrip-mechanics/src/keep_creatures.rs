//! "Each player chooses any number of creatures they control with total power 4 or less, then sacrifices all other
//! creatures they control." Destined Confrontation and Slaughter the Strong print it.

use crate::{choose, select};
use cantrip_api::*;

const TOTAL_POWER_4_OR_LESS: &[select::Part] = &[select::total_power_at_most(4)];

/// "Each player chooses any number of creatures they control with total power 4 or less, then sacrifices all other creatures
/// they control." (CR 101.4, 608.2d, 701.21a): in turn order, each player chooses from the creatures they control, knowing what
/// the players before them chose; nothing is sacrificed until every choice is made, and then every creature not chosen is
/// sacrificed at once.
pub fn each_player_keeps_creatures_of_total_power_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::Selection::of(select::ANY_NUMBER, TOTAL_POWER_4_OR_LESS).called("creature");
    let mut doomed: Vec<(PlayerId, ObjectId)> = Vec::new();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    crate::players::each_in_turn(g, &players, |g, who| {
        let creatures: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        let kept = choose::select(g, who, item.object, Purpose::Keep, creatures.clone(), rule.clone())?;
        doomed.extend(creatures.into_iter().filter(|id| !kept.contains(id)).map(|id| (who, id)));
        Ok(())
    })?;
    g.sacrifice_each(&doomed);
    Ok(())
}
