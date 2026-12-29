use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

fn their_end_step(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::enchanted_players_step(q, source, event, Step::End)
}

/// Whether `attacked` is `player` or a planeswalker they control (CR 508.1b): not a battle they protect.
fn is_player_or_their_planeswalker(q: &dyn Query, attacked: Target, player: PlayerId) -> bool {
    attacked == Target::Player(player)
        || matches!(attacked, Target::Object(o) if q.controller(o) == player && q.chars(o).is(CardType::Planeswalker))
}

/// "When you attack enchanted opponent or a planeswalker they control or when they attack you or a planeswalker you control"
/// (CR 508.3e): once for a declaration with an attacker of either kind, "you" being this Aura's controller.
fn an_attack_between_you_and_them(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::AttackersDeclared { .. } = event else { return None };
    let them = q.obj(me.source).attached_player?;
    let broken = q.state().attackers.iter().any(|a| {
        let by = q.controller(a.id);
        (by == me.controller && is_player_or_their_planeswalker(q, a.target, them))
            || (by == them && is_player_or_their_planeswalker(q, a.target, me.controller))
    });
    broken.then_some(()).and(Fired::PLAIN)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::OPPONENT),
    abilities: &[
        triggered(
            when(EventMask::STEP_BEGAN, their_end_step),
            |g, item| effects::you_and_that_player_each_draw(g, item, 1),
            "At the beginning of enchanted opponent's end step, you and that player each draw a card.",
        ),
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, an_attack_between_you_and_them),
            effects::sacrifice_self,
            "When you attack enchanted opponent or a planeswalker they control or when they attack you or a planeswalker you control, sacrifice this Aura.",
        ),
    ],
    ..oracle::TENUOUS_TRUCE
};
