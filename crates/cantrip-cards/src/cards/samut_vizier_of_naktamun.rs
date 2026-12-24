use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control deals combat damage to a player, if that creature entered this turn, draw a card" (CR 510.2,
/// 603.4): the creature_you_control matcher, for a creature that had entered this turn as it dealt the damage (read then, as the
/// damage is dealt; entering this turn cannot stop being true within the turn).
fn creature_that_entered_this_turn_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source: from, .. } = event else { return None };
    if !history::entered_this_turn(q.history(), *from) {
        return None;
    }
    triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_that_entered_this_turn_deals_combat_damage_to_player),
        |g, item| effects::draw(g, item, 1),
        "Whenever a creature you control deals combat damage to a player, if that creature entered this turn, draw a card.",
    )],
    ..oracle::SAMUT_VIZIER_OF_NAKTAMUN
};
