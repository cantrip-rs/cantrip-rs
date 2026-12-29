use cantrip_api::*;
use cantrip_mechanics::{library, statics};
use cantrip_oracle as oracle;

/// "Whenever an opponent attacks you and/or one or more planeswalkers you control" (CR 508.1, 603.2c): once for each declaration
/// with at least one attacker on you or your planeswalkers, however many, not a battle. The attacking player is the subject.
fn an_opponent_attacks_you_or_your_planeswalkers(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, .. }
            if q.state().opponents(me.controller).any(|o| o == *player)
                && q.state().attackers.iter().any(|a| statics::attacks_you_or_your_planeswalker(q, me, a.target)) =>
        {
            Fired::about(Target::Player(*player))
        }
        _ => None,
    }
}

/// "Exile the top card of that player's library. You may play that card for as long as it remains exiled, and you may spend mana
/// as though it were mana of any color to cast it." (CR 406, 305.1, 601.3, 609.4b)
fn exile_their_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = item.subject.player() else { return Ok(()) };
    let grant = PlayGrant { lands: true, any_color: true, ..PlayGrant::CAST };
    library::exile_top_may_play(g, attacker, 1, item.controller, grant);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, an_opponent_attacks_you_or_your_planeswalkers),
        exile_their_top_card,
        "Whenever an opponent attacks you and/or one or more planeswalkers you control, exile the top card of that player's library. You may play that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast it.",
    )],
    ..oracle::CUNNING_RHETORIC
};
