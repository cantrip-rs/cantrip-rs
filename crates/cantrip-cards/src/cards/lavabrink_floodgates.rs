use cantrip_api::*;
use cantrip_mechanics::{choose, effects, triggers};
use cantrip_oracle as oracle;

const PUT: u8 = 0;
const REMOVE: u8 = 1;
const NEITHER: u8 = 2;

/// "That player may put a doom counter on this artifact or remove a doom counter from it. Then if it has three or more doom counters
/// on it, sacrifice this artifact. When you do, ..." (CR 608.2c-d): the player whose upkeep it is chooses, removing one only if there
/// is one; the artifact's controller sacrifices it (CR 701.21a), and only then does the reflexive ability trigger (CR 603.12).
fn doom_counter_then_sacrifice_at_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(active) = item.subject else { return Ok(()) };
    let this = g.card_id(&CARD);
    let mut options = vec![PUT];
    if g.state().obj(item.object).counters(CounterKind::Doom) > 0 {
        options.push(REMOVE);
    }
    options.push(NEITHER);
    let labels = options.iter().map(|&i| Label::Card(this, i)).collect();
    match options[choose::one_of(g, active, item.object, labels)? as usize] {
        PUT => g.add_counters(item.object, CounterKind::Doom, 1),
        REMOVE => {
            let _ = g.remove_counters(item.object, CounterKind::Doom, 1);
        }
        _ => {}
    }
    g.end_sentence();
    if g.state().obj(item.object).counters(CounterKind::Doom) >= 3 && !g.sacrifice(item.controller, &[item.object]).is_empty() {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
    }
    Ok(())
}

/// "It deals 6 damage to each creature" (CR 120.3): dealt by the artifact as it last was on the battlefield (CR 113.7a).
fn six_damage_to_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 6);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_n(Mana::R, 2), "{T}: Add {R}{R}."),
        triggered(
            triggers::EACH_PLAYERS_UPKEEP,
            doom_counter_then_sacrifice_at_three,
            "At the beginning of each player's upkeep, that player may put a doom counter on this artifact or remove a doom counter from it. Then if it has three or more doom counters on it, sacrifice this artifact. When you do, it deals 6 damage to each creature.",
        ),
    ],
    delayed: &[delayed_trigger(six_damage_to_each_creature, "When you do, it deals 6 damage to each creature.")],
    labels: &["Put a doom counter", "Remove a doom counter", "Neither"],
    ..oracle::LAVABRINK_FLOODGATES
};
