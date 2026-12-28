use cantrip_api::*;
use cantrip_mechanics::triggers::{this_attacks, this_dies};
use cantrip_mechanics::{cards_in_hand, discard_at_random, each_of_players_sacrifices, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks or dies" (CR 508.1m, 700.4, 603.10a).
fn this_attacks_or_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    this_attacks(q, source, event).or_else(|| this_dies(q, source, event))
}

/// "Target opponent draws three cards, then discards three cards at random." (CR 121.1, 701.9b.)
fn draw_three_discard_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.draw(player, 3);
    g.end_sentence();
    discard_at_random(g, player, 3);
    Ok(())
}

/// "Target opponent sacrifices a nontoken artifact of their choice." (CR 701.21a.)
fn sacrifice_a_nontoken_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    each_of_players_sacrifices(g, &[player], item.object, 1, targets::is_nontoken_artifact)?;
    Ok(())
}

/// "This creature deals damage to target opponent equal to the number of cards in their hand." (CR 120.3, 608.2h, 113.7a):
/// the hand counted as this resolves; the creature as it last was if it has left.
fn damage_for_their_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let held = cards_in_hand(g, player) as u32;
    g.damage(item.object, Target::Player(player), held);
    Ok(())
}

/// "Each mode must target a different player" (CR 700.2, 601.2c): a target opponent none of the modes before it took.
fn a_different_opponent(q: &dyn Query, asker: &Asker, target: Target) -> bool {
    (targets::OPPONENT.filter)(q, asker, target) && !q.chosen_targets().contains(&target)
}

/// The most modes that could be chosen (CR 700.2a, 603.3c): as many as opponents this ability can target.
fn opponents_it_can_target(q: &dyn Query, asker: &Asker) -> u32 {
    q.state().opponents(asker.controller).filter(|&player| q.can_target(asker, Target::Player(player))).count() as u32
}

static MODAL: ModalDef = modes(&[
    mode(draw_three_discard_three, "Target opponent draws three cards, then discards three cards at random.").targets(&[target(a_different_opponent)]),
    mode(sacrifice_a_nontoken_artifact, "Target opponent sacrifices a nontoken artifact of their choice.").targets(&[target(a_different_opponent)]),
    mode(damage_for_their_hand, "This creature deals damage to target opponent equal to the number of cards in their hand.")
        .targets(&[target(a_different_opponent)]),
])
.choose(1, ModalDef::COUNTED);

// Flying is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        when(EventMask(EventMask::ATTACKS.0 | EventMask::ZONE_CHANGE.0), this_attacks_or_dies),
        &MODAL,
        "Whenever this creature attacks or dies, choose one or more. Each mode must target a different player.\n\u{2022} Target opponent draws three cards, then discards three cards at random.\n\u{2022} Target opponent sacrifices a nontoken artifact of their choice.\n\u{2022} This creature deals damage to target opponent equal to the number of cards in their hand.",
    )
    .counted_by(opponents_it_can_target)],
    ..oracle::BALOR
};
