use cantrip_api::*;
use cantrip_mechanics::dethrone;
use cantrip_mechanics::triggers::{has_most_life, THIS_ATTACKS_FOR_THE_FIRST_TIME_EACH_TURN};
use cantrip_oracle as oracle;

/// The intervening "if it's attacking the player with the most life or tied for most life" (CR 603.4), asked as the
/// ability triggers and again as it resolves: this creature is attacking a player - not a planeswalker or a battle, and
/// not nothing once removed from combat (CR 506.4) - and no player in the game has more life than that player. Unlike
/// dethrone, a change of life totals before it resolves matters (the rulings).
fn attacking_the_player_with_the_most_life(q: &dyn Query, me: &Asker) -> bool {
    q.state().attackers.iter().any(|a| a.id == me.source && matches!(a.target, Target::Player(p) if has_most_life(q, p)))
}

/// "Untap all attacking creatures (CR 701.26b). After this phase, there is an additional combat phase" (CR 500.8).
fn untap_attackers_and_extra_combat(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let attacking: Vec<ObjectId> = g.state().attackers.iter().map(|a| a.id).collect();
    g.untap_together(&attacking);
    g.add_combat_phase();
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        dethrone::TRIGGER,
        triggered(
            THIS_ATTACKS_FOR_THE_FIRST_TIME_EACH_TURN,
            untap_attackers_and_extra_combat,
            "Whenever this creature attacks for the first time each turn, if it's attacking the player with the most life or tied for most life, untap all attacking creatures. After this phase, there is an additional combat phase.",
        )
        .condition(attacking_the_player_with_the_most_life),
    ],
    ..oracle::SCOURGE_OF_THE_THRONE
};
