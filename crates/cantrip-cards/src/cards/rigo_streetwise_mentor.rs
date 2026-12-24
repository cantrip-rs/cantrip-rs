use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you attack a player or planeswalker with one or more creatures with power 1 or less" (CR 508.1m, 603.2): once for
/// each player or planeswalker the controller attacks with a creature of power 1 or less. The declaration's first creature
/// attacking that player or planeswalker is the event (the one the ability is about), and it fires only if any creature the
/// controller declared attacking it has power 1 or less, whichever was declared first. A battle is not a player or
/// planeswalker (CR 508.1b), so attacking one does not count.
fn you_attack_a_player_or_planeswalker_with_a_creature_of_power_one_or_less(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, defender, .. } = event else { return None };
    if q.controller(*attacker) != me.controller {
        return None;
    }
    let defends_ok = match defender {
        Target::Player(_) => true,
        Target::Object(id) => q.chars(*id).is(CardType::Planeswalker),
        _ => false,
    };
    if !defends_ok {
        return None;
    }
    let mine: Vec<ObjectId> =
        q.state().attackers.iter().filter(|a| a.target == *defender && q.controller(a.id) == me.controller).map(|a| a.id).collect();
    if mine.first() != Some(attacker) {
        return None;
    }
    if mine.iter().any(|id| q.chars(*id).power.is_some_and(|p| i32::from(p) <= 1)) {
        Fired::about(*defender)
    } else {
        None
    }
}

/// "Rigo enters with a shield counter on it" (CR 614.1c, 122.1c): the shield counter replaces the next destruction or damage
/// (CR 122.1c), so it is put on as Rigo enters. "Whenever you attack a player or planeswalker with one or more creatures with
/// power 1 or less, draw a card" is the attack trigger above, one draw per player or planeswalker attacked (CR 603.2).
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::Shield as usize }>),
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_a_player_or_planeswalker_with_a_creature_of_power_one_or_less),
        |g, item| effects::draw(g, item, 1),
        "Whenever you attack a player or planeswalker with one or more creatures with power 1 or less, draw a card.",
    )],
    ..oracle::RIGO_STREETWISE_MENTOR
};
