use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const SIGN: Question = Question::new(
    "DiscardHandForContract",
    "discard your hand?",
    "If you do, you draw seven cards and get a contract counter",
    "Discard hand, draw seven",
    "Keep hand",
)
.no_default();

/// "Whenever Miss Highwater deals combat damage to a player who doesn't have a contract counter" (CR 510.2, 603.2): asked of the player
/// as the damage is dealt and not again; the player damaged is the subject.
fn deals_combat_damage_to_a_player_without_a_contract(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let fired = triggers::deals_combat_damage_to_player_subject(q, source, event)?;
    let Target::Player(them) = fired.subject else { return None };
    (q.state().player(them).contract() == 0).then_some(fired)
}

/// "They may discard their hand. If they do, they draw seven cards and get a contract counter. For as long as they have a contract counter,
/// when they lose the game, ..." (CR 118.12, 608.2c, 603.7): the choice is that player's, an empty hand discarded too. The last sentence is
/// not part of "if they do": whatever they chose, it applies if they have a contract counter now, from this or another resolution, and
/// does nothing if they have none, its duration never beginning (CR 611.2b).
fn offer_the_contract(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(them) = item.subject else { return Ok(()) };
    if !g.state().in_game(them) {
        return Ok(());
    }
    if effects::ask_may(g, them, item.object, Purpose::Ask(&SIGN))? {
        g.discard_hand(them);
        g.draw(them, 7);
        g.give_contract(them, 1);
    }
    if g.state().player(them).contract() > 0 {
        let owed = AbilityRef::delayed(item.ability.card, 0);
        g.delayed_trigger(DelayedWhen::WhenEvent, item.object, item.controller, owed, Target::Player(them));
    }
    Ok(())
}

/// "For as long as they have a contract counter, when they lose the game" (CR 104.3, 603.10f): the player this ability is about, still with
/// a counter as they lose.
fn the_signer_loses(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::GameLost { player, .. } if q.event_subject() == Target::Player(*player) && q.state().player(*player).contract() > 0 => Fired::about(Target::Player(*player)),
        _ => None,
    }
}

/// "For each artifact and creature they controlled, create a token that's a copy of it" (CR 800.4i, 707.2): one for each permanent that was
/// either, or both, as they left the game, all entering together.
fn copy_what_they_controlled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(them) = item.subject else { return Ok(()) };
    let controlled = g.permanents_of(them).into_iter().filter(|&id| {
        let chars = g.chars(id);
        chars.is(CardType::Artifact) || chars.is(CardType::Creature)
    });
    let copies: Vec<(Copiable, PlayerId)> = controlled.map(|id| (g.copiable_values(id), item.controller)).collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

/// Menace is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, deals_combat_damage_to_a_player_without_a_contract),
        offer_the_contract,
        "Whenever Miss Highwater deals combat damage to a player who doesn't have a contract counter, they may discard their hand. If they do, they draw seven cards and get a contract counter. For as long as they have a contract counter, when they lose the game, for each artifact and creature they controlled, create a token that's a copy of it.",
    )],
    delayed: &[triggered(
        when_asked(EventMask::GAME_OVER, the_signer_loses),
        copy_what_they_controlled,
        "when they lose the game, for each artifact and creature they controlled, create a token that's a copy of it.",
    )],
    ..oracle::MISS_HIGHWATER
};
