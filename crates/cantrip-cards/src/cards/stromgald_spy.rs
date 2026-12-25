use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "RevealHand",
    "have the defending player play with their hand revealed for as long as this creature remains on the battlefield?",
    "It then assigns no combat damage this turn",
    "Reveal hand",
    "Don't",
);

/// "Whenever this creature attacks and isn't blocked" (CR 509.1h, 509.3g): the defending player (CR 508.5) is kept with the
/// trigger, for one that resolves once the creature has left combat.
fn this_attacks_and_isnt_blocked(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Unblocked { attacker, .. } if *attacker == me.source => {
            Fired::about(Target::Player(q.defending_player(*attacker)?))
        }
        _ => None,
    }
}

/// "You may have defending player play with their hand revealed for as long as this creature remains on the battlefield. If you
/// do, this creature assigns no combat damage this turn" (CR 611.2b, 118.12). If the Spy has left the battlefield, the first
/// effect never begins (CR 611.2b).
fn may_reveal_the_defenders_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.add_lasting_rule(item, HAND_REVEALED, item.subject, Duration::WhileSourceOnBattlefield);
        g.end_sentence();
        g.add_effect(item.object, item.object, EffectKind::NoCombatDamageAssignment, Duration::EndOfTurn);
    }
    Ok(())
}

const HAND_REVEALED: u8 = 0;

/// The cards in that player's hand, those drawn later too.
fn in_that_players_hand(q: &dyn Query, _: &Asker, player: Target, id: ObjectId) -> bool {
    q.obj(id).zone.is(ZoneKind::Hand) && Target::Player(q.obj(id).owner) == player
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::UNBLOCKED, this_attacks_and_isnt_blocked),
        may_reveal_the_defenders_hand,
        "Whenever this creature attacks and isn't blocked, you may have defending player play with their hand revealed for as long as this creature remains on the battlefield. If you do, this creature assigns no combat damage this turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "Defending player plays with their hand revealed for as long as this creature remains on the battlefield.",
        rule: LastingRuleKind::RevealedInHand,
        applies: in_that_players_hand,
    }],
    ..oracle::STROMGALD_SPY
};
