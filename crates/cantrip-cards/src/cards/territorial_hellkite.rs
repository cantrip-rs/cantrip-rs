use cantrip_api::*;
use cantrip_mechanics::{library, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// The players `creature` attacked during `player`'s last combat: the latest combat phase of theirs before the one now (CR 506.1),
/// in this turn or an earlier one. A turn they took without a combat phase is passed over, so this is not `history::last_turn_of`.
/// Attackers are declared only by the player whose turn it is (CR 508.1), so what they declared between the beginnings of those two
/// combats is that combat's. An opponent whose planeswalker it attacked was not attacked (CR 508.1b).
fn players_attacked_in_the_last_combat_of(q: &dyn Query, player: PlayerId, creature: ObjectId) -> Vec<PlayerId> {
    let records = q.history().all();
    let mut combats = (0..records.len())
        .rev()
        .filter(|&i| records[i].active == player && matches!(records[i].event, Event::StepBegan { step: Step::BeginCombat }));
    let (Some(now), Some(last)) = (combats.next(), combats.next()) else { return Vec::new() };
    records[last..now]
        .iter()
        .filter(|r| r.active == player)
        .filter_map(|r| match r.event {
            Event::Attacks { attacker, defender: Target::Player(p), .. } if attacker == creature => Some(p),
            _ => None,
        })
        .collect()
}

/// "Choose an opponent at random that this creature didn't attack during your last combat. This creature attacks that player this
/// combat if able. If you can't choose an opponent this way, tap this creature."
fn choose_opponent_to_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.object;
    let attacked = players_attacked_in_the_last_combat_of(&*g, item.controller, this);
    let candidates: Vec<PlayerId> = g.state().opponents(item.controller).filter(|p| !attacked.contains(p)).collect();
    match library::random_of(g, &candidates) {
        Some(chosen) => {
            g.add_effect(this, this, EffectKind::MustAttackAt(Target::Player(chosen)), Duration::EndOfCombat);
        }
        None => {
            g.tap(this);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        choose_opponent_to_attack,
        "At the beginning of combat on your turn, choose an opponent at random that this creature didn't attack during your last combat. This creature attacks that player this combat if able. If you can't choose an opponent this way, tap this creature.",
    )],
    ..oracle::TERRITORIAL_HELLKITE
};
