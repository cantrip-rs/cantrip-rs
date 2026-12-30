use cantrip_api::*;
use cantrip_mechanics::{choose, players, select, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Each player chooses a nonland permanent and puts a doom counter on it." (CR 101.4, 608.2d): in turn order from the active player, each
/// knowing the choices before theirs, then the counters are put on together. Nothing is targeted.
fn each_player_marks_a_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut marks: Vec<(PlayerId, ObjectId, CounterKind, i32)> = Vec::new();
    players::each_in_turn(g, &players, |g, player| {
        let permanents: Vec<ObjectId> = g.state().battlefield().to_vec().into_iter().filter(|&id| targets::permanent(g, id) && !g.chars(id).is(CardType::Land)).collect();
        let chosen = choose::select(g, player, item.object, Purpose::Choose, permanents, select::cards(select::as_many_as_can(1)))?;
        marks.extend(chosen.into_iter().map(|id| (player, id, CounterKind::Doom, 1)));
        Ok(())
    })?;
    g.add_counters_together_by(&marks);
    Ok(())
}

/// "Destroy each permanent with a doom counter on it." (CR 701.8, 122.1): whatever put the counter there.
fn destroy_the_doomed(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> =
        g.state().battlefield().to_vec().into_iter().filter(|&id| targets::permanent(g, id) && g.obj(id).counters(CounterKind::Doom) > 0).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, each_player_marks_a_permanent, "When this artifact enters, each player chooses a nonland permanent and puts a doom counter on it."),
        ability(
            cost("{2}").and(TAP).and(SACRIFICE_THIS),
            destroy_the_doomed,
            "{2}, {T}, Sacrifice this artifact: Destroy each permanent with a doom counter on it.",
        ),
    ],
    ..oracle::EYE_OF_DOOM
};
