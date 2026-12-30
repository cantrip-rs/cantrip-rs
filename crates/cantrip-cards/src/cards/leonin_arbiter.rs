use cantrip_api::*;
use cantrip_oracle as oracle;

/// Whether `player` ignores this permanent's effect: they paid {2} for it, and "until end of turn" isn't over (CR 514.2). Each
/// player pays for themself, for each Leonin Arbiter (its rulings).
fn ignores(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    q.state().effects.iter().any(|e| e.source == asker.source && e.kind == EffectKind::IgnoresEffect(player))
}

/// "Players can't search libraries." (CR 101.2, 701.23): no player may search any library, whoever controls the spell or
/// ability that tells them to, unless they ignore this. The rest of what it says is still done, a shuffle included.
fn players_cant_search(q: &dyn Query, asker: &Asker, _: PlayerId, player: PlayerId, kind: CauseKind) -> bool {
    !matches!(kind, CauseKind::Search { .. }) || ignores(q, asker, player)
}

/// The player who pays ignores this permanent's effect, whatever library they search, as often as they are told to. They may pay
/// any time they have priority, one who ignores it already too (CR 116.2d).
fn ignore_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(item.controller, item.object, EffectKind::IgnoresEffect(item.controller), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cause_rules: &[players_cant_search],
    any_player_actions: &[AnyPlayerAction { ability: 0, offered: |_, _, _| true }],
    delayed: &[ability(cost("{2}"), ignore_until_end_of_turn, "Any player may pay {2} for that player to ignore this effect until end of turn.").special_action()],
    ..oracle::LEONIN_ARBITER
};
