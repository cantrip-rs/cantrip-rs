use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// Whether no creature other than `attacker` is attacking `player` (CR 508.1k): one put onto the battlefield attacking them
/// counts.
fn no_other_attacks(q: &dyn Query, attacker: ObjectId, player: PlayerId) -> bool {
    !q.state().attackers.iter().any(|a| a.id != attacker && a.target == Target::Player(player))
}

/// "Whenever a creature you control attacks a player, if no other creatures are attacking that player" (CR 508.3a, 603.4):
/// a creature of its controller's attacking a player, not a planeswalker or battle, and the only one attacking them. The
/// trigger is about that creature.
fn lone_attacker_of_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_attacks(q, me, event)?;
    let Event::Attacks { attacker, defender: Target::Player(player), .. } = *event else { return None };
    no_other_attacks(q, attacker, player).then_some(fired)
}

/// The intervening "if" asked again as the ability resolves (CR 603.4): "that player" is the one the creature was declared to
/// attack this combat, whatever has happened to it since. The trigger's own matcher asks it as the creature attacks, where
/// there is no subject yet.
fn still_no_other_attacker(q: &dyn Query, _: &Asker) -> bool {
    let Target::Object(creature) = q.event_subject() else { return true };
    history::this_combat(q)
        .iter()
        .find_map(|r| match r.event {
            Event::Attacks { attacker, defender: Target::Player(player), .. } if attacker == creature => Some(player),
            _ => None,
        })
        .is_none_or(|player| no_other_attacks(q, creature, player))
}

/// "It can't be blocked this turn" (CR 509.1b, 611.2): the attacking creature the trigger is about, if still on the battlefield.
fn it_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if targets::permanent(g, creature) {
        g.add_effect(item.object, creature, EffectKind::CantBeBlocked, Duration::EndOfTurn);
    }
    Ok(())
}

static STANDOFF_OR_GHOST: ModalDef = modes(&[
    mode(effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::DoubleStrike]).0 }>, "Standoff \u{2014} It gains double strike until end of turn."),
    mode(it_cant_be_blocked, "Ghost \u{2014} It can't be blocked this turn."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, effects::draw_a_card, "Whenever Jin Sakai deals combat damage to a player, draw a card."),
        modal_triggered(
            when_asked(EventMask::ATTACKS, lone_attacker_of_a_player),
            &STANDOFF_OR_GHOST,
            "Whenever a creature you control attacks a player, if no other creatures are attacking that player, choose one \u{2014} Standoff \u{2014} It gains double strike until end of turn; or Ghost \u{2014} It can't be blocked this turn.",
        )
        .condition(still_no_other_attacker),
    ],
    ..oracle::JIN_SAKAI_GHOST_OF_TSUSHIMA
};
