use cantrip_api::*;
use cantrip_mechanics::{effects, history, replacements, triggers};
use cantrip_oracle as oracle;

use super::undercity::CARD as UNDERCITY;

/// "Instead exile it and put a hit counter on it" (CR 614.1a, 614.6): the card arrives in exile with the counter, as no counter
/// survives a zone change (CR 122.2).
fn exile_it_with_a_hit_counter(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    replacements::exile_instead_apply(q, asker, proposal);
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::Hit as usize] += 1;
    }
}

/// "Defending player loses 1 life for each card they own in exile with a hit counter on it" (CR 508.5, 119.3): one loss of it all,
/// for every such card, whichever object put the counter on it.
fn defending_player_loses_life_for_their_hit_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    let hits = g.state().zone(Zone::exile(defending)).iter().filter(|&&card| g.obj(card).counters(CounterKind::Hit) > 0).count();
    g.lose_life(defending, hits as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::take_the_initiative, "When this creature enters, you take the initiative."),
        triggered(
            triggers::THIS_ATTACKS,
            defending_player_loses_life_for_their_hit_cards,
            "Whenever this creature attacks, if you've completed a dungeon, defending player loses 1 life for each card they own in exile with a hit counter on it.",
        )
        .condition(|q, asker| history::completed_a_dungeon(q, asker.controller)),
    ],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        replacements::opponents_creature_would_die,
        exile_it_with_a_hit_counter,
        "If a creature an opponent controls would die, instead exile it and put a hit counter on it.",
    )],
    ..oracle::RAVENLOFT_ADVENTURER
};

pub static EXTRA: &[&CardDef] = &[&UNDERCITY];
