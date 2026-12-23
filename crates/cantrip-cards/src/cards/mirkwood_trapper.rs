use cantrip_api::*;
use cantrip_mechanics::{choose, effects, pump, select, targets};
use cantrip_oracle as oracle;

/// Whether a creature is attacking this player, and not only a planeswalker or a battle of theirs (CR 508.3e).
fn a_creature_attacks(q: &dyn Query, player: PlayerId) -> bool {
    q.state().attackers.iter().any(|a| a.target == Target::Player(player))
}

/// "Whenever a player attacks you" (CR 508.3e): once for a declaration of attackers with one or more of them attacking this
/// ability's controller. An attacked planeswalker or battle does not make it "you".
fn a_player_attacks_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { .. } if a_creature_attacks(q, me.controller) => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever a player attacks" (CR 508.3d): once for a declaration of attackers, this ability's controller's own too. The
/// ability is about the attacking player.
fn a_player_attacks(_: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, .. } => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "If they aren't attacking you" (CR 603.4): asked as attackers are declared and again as the ability resolves. A player who
/// attacks only your planeswalker, or a battle you protect, isn't attacking you (the ruling).
fn they_are_not_attacking_you(q: &dyn Query, asker: &Asker) -> bool {
    !a_creature_attacks(q, asker.controller)
}

/// "That player chooses an attacking creature. It gets +2/+0 until end of turn" (CR 608.2d, 611.2a): the attacking player
/// chooses, among the creatures attacking as the ability resolves. Nothing is targeted.
fn that_player_pumps_an_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let attackers: Vec<ObjectId> = g.state().attackers.iter().map(|a| a.id).collect();
    let rule = select::creature_permanents(select::exactly(1)).called("attacking creature");
    let chosen = choose::select(g, player, item.object, Purpose::Choose, attackers, rule)?;
    if let Some(&creature) = chosen.first() {
        pump(g, item.object, creature, 2, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, a_player_attacks_you),
            effects::target_creature_gets::<-2, 0>,
            "Whenever a player attacks you, target attacking creature gets -2/-0 until end of turn.",
        )
        .targets(&[targets::ATTACKING_CREATURE]),
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, a_player_attacks),
            that_player_pumps_an_attacker,
            "Whenever a player attacks, if they aren't attacking you, that player chooses an attacking creature. It gets +2/+0 until end of turn.",
        )
        .condition(they_are_not_attacking_you),
    ],
    ..oracle::MIRKWOOD_TRAPPER
};
