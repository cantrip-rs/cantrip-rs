use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever an opponent attacks, if they attacked you and/or a planeswalker you control" (CR 508.3d, 508.6, 603.4): once for an
/// opponent's declaration of attackers, however many of them attack, with one or more of them attacking the controller or a
/// planeswalker of theirs; a battle is neither. Whom that player attacked is settled with the declaration ("attacked"), so the
/// answer can't be another as the ability resolves, and it is asked here alone.
fn opponent_attacked_you_or_your_planeswalker(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::AttackersDeclared { player, .. } = event else { return None };
    let yours = |target: Target| {
        target == Target::Player(me.controller)
            || target.object().is_some_and(|id| q.controller(id) == me.controller && q.chars(id).is(CardType::Planeswalker))
    };
    if q.state().opponents(me.controller).any(|o| o == *player) && q.state().attackers.iter().any(|a| yours(a.target)) {
        Fired::PLAIN
    } else {
        None
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, opponent_attacked_you_or_your_planeswalker),
        effects::draw_a_card,
        "Whenever an opponent attacks, if they attacked you and/or a planeswalker you control, draw a card.",
    )],
    ..oracle::EVER_WATCHING_THRESHOLD
};
