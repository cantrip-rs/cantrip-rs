use cantrip_api::*;
use cantrip_mechanics::{effects, monarch, triggers};
use cantrip_oracle as oracle;

/// "When your commander deals combat damage to a player" (CR 903.3, 510.2): a commander the ability's controller owns, whoever
/// controls it.
fn your_commander_deals_combat_damage_to_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(_), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.obj(*source).commander && q.obj(*source).owner == me.controller =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "At the beginning of the monarch's end step" (CR 513.1, 726.1), about the player who is the monarch then, whoever controls this.
fn the_monarchs_end_step(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::each_players_end_step(q, source, event).filter(|fired| fired.subject.player().is_some_and(|p| q.state().player(p).monarch))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, your_commander_deals_combat_damage_to_a_player),
            effects::become_monarch,
            "When your commander deals combat damage to a player, if there is no monarch, you become the monarch.",
        )
        .condition(monarch::there_is_no_monarch),
        triggered(
            when(EventMask::STEP_BEGAN, the_monarchs_end_step),
            effects::that_player_draws_an_additional_card,
            "At the beginning of the monarch's end step, that player draws a card.",
        ),
    ],
    ..oracle::ARCHIVIST_OF_GONDOR
};
