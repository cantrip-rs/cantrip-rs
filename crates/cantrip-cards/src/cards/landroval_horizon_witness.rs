use cantrip_api::*;
use cantrip_mechanics::targets::ATTACKING_CREATURE_WITHOUT_FLYING;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever two or more creatures you control attack a player" (CR 508.1b, 508.3, 603.2c): as `triggers::you_attack_a_player`, once
/// for each player attacked, but only for one that two or more of this controller's creatures were declared attacking. A creature
/// attacking a planeswalker or battle is not attacking a player, and one put onto the battlefield attacking was never declared
/// (CR 508.4).
fn two_or_more_creatures_you_control_attack_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_attack_a_player(q, me, event)?;
    (q.state().attackers.iter().filter(|a| a.target == fired.subject).count() >= 2).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, two_or_more_creatures_you_control_attack_a_player),
        effects::first_target_gains_flying,
        "Whenever two or more creatures you control attack a player, target attacking creature without flying gains flying until end of turn.",
    )
    .targets(&[ATTACKING_CREATURE_WITHOUT_FLYING])],
    ..oracle::LANDROVAL_HORIZON_WITNESS
};
