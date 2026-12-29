use cantrip_api::*;
use cantrip_mechanics::{combat, effects};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on this creature, then you may reselect which player this creature is attacking" (CR 508.7, 508.7c):
/// "you" is the activator, the attacked player. Only players are offered, never a planeswalker or a battle, and never its
/// controller ("It can't attack its controller"). One that has left the battlefield gets nothing and attacks nothing.
fn grow_and_reselect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.object;
    if !g.is_on_battlefield(this) {
        return Ok(());
    }
    g.add_counters(this, CounterKind::PlusOne, 1);
    g.end_sentence();
    let now = combat::attacked_by(g, this);
    combat::may_reselect_among(
        g,
        item,
        this,
        "Reselect which player that creature is attacking (choose none to leave it attacking what it was).",
        |t| matches!(t, Target::Player(_)) && t != now,
    )
}

/// "Only the player this creature is attacking may activate this ability" (CR 602.2): that player, and no one while it attacks
/// a planeswalker or a battle, or nothing.
fn the_player_it_is_attacking(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    combat::attacked_by(q, asker.source) == Target::Player(player)
}

/// "... and only during the declare attackers step" (CR 602.5b).
fn during_the_declare_attackers_step(q: &dyn Query, _: &Asker) -> bool {
    q.state().turn.step() == Step::DeclareAttackers
}

pub static CARD: CardDef = CardDef {
    // "This creature enters with X +1/+1 counters on it" (CR 107.3m, 614.1c).
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[ability(
        cost("{2}"),
        grow_and_reselect,
        "{2}: Put a +1/+1 counter on this creature, then you may reselect which player this creature is attacking. Only the player this creature is attacking may activate this ability and only during the declare attackers step. (It can't attack its controller.)",
    )
    .condition(during_the_declare_attackers_step)
    .activated_by(the_player_it_is_attacking)],
    ..oracle::CAPRICOPIAN
};
