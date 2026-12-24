use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

fn permanent_the_slots_opponent_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id))
}

/// "For each player" is the controller and each opponent (a slot each, in seat order), and none may be left out: with a player who
/// controls no legal target, the ability is removed from the stack (CR 601.2c, 603.3d, ruling 2018-07-13).
const YOUR_OWN: TargetSpec = targets::PERMANENT_YOU_CONTROL.labelled("Permanent you control");
const FOR_EACH_OPPONENT: TargetSpec =
    target(permanent_the_slots_opponent_controls).between(1, TargetSpec::EACH_OPPONENT).labelled("Permanent {player} controls");

/// The targets still legal are sacrificed together, each by the player who controls it (CR 701.21a, 608.2b). Then each player whose
/// permanent was really sacrificed reveals the top card of their library (CR 701.20a), and the permanent cards among those revealed
/// (CR 110.4a) enter together, each under the control of the player who revealed it (CR 101.4, 110.2a). The others stay on top.
fn sacrifice_then_reveal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrifices: Vec<(PlayerId, ObjectId)> = targets::legal_objects(g, item).into_iter().map(|id| (g.controller(id), id)).collect();
    let left = g.sacrifice_each(&sacrifices);
    let mut entering = Vec::new();
    for player in g.state().apnap() {
        if !sacrifices.iter().any(|(who, id)| *who == player && left.permanents().contains(id)) {
            continue;
        }
        let Some(top) = g.state().library_top(player) else { continue };
        g.reveal(player, &[top]);
        if targets::is_permanent_card(&g.chars(top)) {
            entering.push((top, player, false, player));
        }
    }
    g.put_all_onto_battlefield_by(&entering, &[])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        sacrifice_then_reveal,
        "Whenever Vaevictis Asmadi attacks, for each player, choose target permanent that player controls. Those players sacrifice those permanents. Each player who sacrificed a permanent this way reveals the top card of their library, then puts it onto the battlefield if it's a permanent card.",
    )
    .targets(&[YOUR_OWN, FOR_EACH_OPPONENT])],
    ..oracle::VAEVICTIS_ASMADI_THE_DIRE
};
