//! Myriad (CR 702.116a): "Whenever this creature attacks, for each opponent other than defending player, you may create a
//! token that's a copy of this creature that's tapped and attacking that player or a planeswalker they control. If one or
//! more tokens are created this way, exile the tokens at end of combat." Each instance triggers separately (CR 702.116b).
//! Caller of the Pack, Dalek Squadron, Herald of the Host, Tabaxi Toucaneers, Tiamat's Fanatics, Warchief Giant and Wyrm's
//! Crossing Patrol print it.
//!
//! A card with myriad lists `TRIGGER` among its `abilities` and `EXILE` as its first `delayed` ability.

use crate::combat::player_or_their_planeswalkers;
use crate::triggers::THIS_ATTACKS;
use cantrip_api::*;

/// "You may create a token ... that player or a planeswalker they control", for one opponent: the choice of whether is the
/// choice of what the token attacks, none being no token. `{player}` is the opponent, whose player and planeswalkers are the
/// candidates.
const LABEL: &str = "Myriad: create a token copy tapped and attacking {player} or a planeswalker they control (choose none to create none)";

/// Whether to create the token for `opponent`, and if so what it attacks (CR 508.4): asked of each opponent other than the
/// defending player, in turn order, before any token is made.
fn choose_for(g: &mut dyn Game, you: PlayerId, source: ObjectId, opponent: PlayerId) -> Result<Option<Target>, Suspend> {
    let candidates = player_or_their_planeswalkers(g, opponent);
    let ask = RequestKind::ChooseTarget { replacing: None, ability: None,
        source,
        purpose: Purpose::EnterAttacking,
        candidates,
        optional: true,
        least: 0,
        count: 1,
        any_number: false,
        label: LABEL,
        slot_player: Some(opponent),
        together: None, obliged: None,
    };
    let Answer::Targets(chosen) = g.ask(you, ask)? else { return Ok(None) };
    Ok(chosen.first().copied())
}

/// "For each opponent other than defending player, you may create a token that's a copy of this creature that's tapped and
/// attacking that player or a planeswalker they control": the copy is of this creature as the ability resolves, or as it last
/// existed if it has left (CR 707.2, 113.7a). The defending player is the one it was attacking, or the controller of the
/// planeswalker it was attacking, as it became an attacking creature this combat (the rulings). The tokens all enter together,
/// tapped (CR 614.1c), and are attacking as they enter (CR 508.4) - never declared as attackers, so nothing that triggers on
/// attackers sees them, myriad itself included. A replacement changes the one creation event (CR 614.1a): a token made in
/// place of an opponent's copy (Doubling Season's twice that many, Draconic Visitor's Dragon) is one of "those tokens" for
/// that opponent, entering tapped and attacking (the Divine Visitation ruling), each further one attacking that player or a
/// planeswalker they control as its controller chooses; a token the replacement adds of its own (Quina's Frog) attacks what
/// its controller chooses (`Game::create_token_copies_attacking_each`). The tokens are exiled at end of combat, if any was
/// created.
fn create_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (me, you) = (item.object, item.controller);
    let Some(defending) = g.defending_player(me) else { return Ok(()) };
    let opponents: Vec<PlayerId> = g.state().turn_order_from(you).filter(|&p| p != you && p != defending).collect();
    let mut entries: Vec<EntersAttacking> = Vec::new();
    for opponent in opponents {
        if let Some(defender) = choose_for(g, you, me, opponent)? {
            entries.push(EntersAttacking { defender, others: player_or_their_planeswalkers(g, opponent) });
        }
    }
    if entries.is_empty() {
        return Ok(());
    }
    let values = g.copiable_values(me);
    let asked: Vec<(Copiable, EntersAttacking)> = entries.into_iter().map(|entry| (values, entry)).collect();
    let copies = g.create_token_copies_attacking_each(&asked, you, true)?;
    if !copies.is_empty() {
        g.delayed_trigger_about(
            DelayedWhen::Step { step: Step::EndOfCombat, on_turn_of: None },
            me,
            you,
            AbilityRef::delayed(item.ability.card, 0),
            &copies,
        );
    }
    Ok(())
}

/// "Exile the tokens at end of combat" (CR 603.7): the tokens the ability created that are still on the battlefield, exiled
/// together (a token that has gone is gone).
fn exile_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tokens = g.event_objects(item).to_vec();
    g.exile_all(&tokens);
    Ok(())
}

/// Myriad, with the reminder text its cards print.
pub const TRIGGER: AbilityDef = triggered(
    THIS_ATTACKS,
    create_copies,
    "Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)",
);

/// Myriad's delayed ability, the card's first `delayed` ability: the tokens are exiled at end of combat.
pub const EXILE: AbilityDef = delayed_trigger(exile_tokens, "Exile the tokens created by myriad at end of combat.");
