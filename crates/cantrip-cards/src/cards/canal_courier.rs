use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Whenever this creature and another creature attack different players" (CR 508.1b, 603.2): one declaration of attackers with
/// this creature attacking a player and another attacking some other player. A creature attacking a planeswalker or a battle
/// attacks no player.
fn this_and_another_attack_different_players(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::AttackersDeclared { .. } = event else { return None };
    let attackers = &q.state().attackers;
    let this = attackers.iter().find(|a| a.id == source)?.target;
    this.player()?;
    if attackers.iter().any(|a| a.target.player().is_some() && a.target != this) { Fired::PLAIN } else { None }
}

/// "This creature can't be blocked this combat" (CR 509.1b, 611.2a).
fn cant_be_blocked_this_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::CantBeBlocked, Duration::EndOfCombat);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch."),
        triggered(
            when(EventMask::ATTACKERS_DECLARED, this_and_another_attack_different_players),
            cant_be_blocked_this_combat,
            "Whenever this creature and another creature attack different players, this creature can't be blocked this combat.",
        ),
    ],
    ..oracle::CANAL_COURIER
};
