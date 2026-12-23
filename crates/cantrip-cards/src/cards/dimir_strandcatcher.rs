use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "The number of opponents being attacked" (CR 508.1b, 608.2h): each opponent still in the game whom a creature that is attacking
/// now attacks, counted once however many creatures attack them. A creature attacking a planeswalker or a battle attacks that
/// permanent, not its controller or protector, so those players do not count.
fn opponents_being_attacked(q: &dyn Query, player: PlayerId) -> usize {
    let state = q.state();
    state.opponents(player).filter(|&opponent| state.attackers.iter().any(|a| a.target == Target::Player(opponent))).count()
}

/// "If three or more cards were put into your graveyard from anywhere other than the battlefield this turn" (CR 603.4): one for
/// each arrival, whether or not the card is still there. A token or a copy of a spell is not a card (CR 108.2b, 707.10a).
fn three_cards_put_into_your_graveyard_from_elsewhere(q: &dyn Query, asker: &Asker) -> bool {
    q.history()
        .select(EventQuery::kind(EventMask::ZONE_CHANGE).to(ZoneKind::Graveyard).this_turn())
        .filter(|r| {
            matches!(r.event, Event::ZoneChange { new, from, to, .. }
                if to == Zone::graveyard(asker.controller) && !from.is(ZoneKind::Battlefield) && q.obj(new).is_card())
        })
        .count()
        >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_ATTACK,
            |g, item| {
                let x = opponents_being_attacked(g, item.controller);
                effects::surveil(g, item, x)
            },
            "Whenever you attack, surveil X, where X is the number of opponents being attacked.",
        ),
        triggered(
            triggers::EACH_END_STEP,
            |g, item| effects::draw(g, item, 1),
            "At the beginning of each end step, if three or more cards were put into your graveyard from anywhere other than the battlefield this turn, draw a card.",
        )
        .condition(three_cards_put_into_your_graveyard_from_elsewhere),
    ],
    ..oracle::DIMIR_STRANDCATCHER
};
