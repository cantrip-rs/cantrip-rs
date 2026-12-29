use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a permanent is returned to a player's hand" (CR 603.10a, 400.7): a permanent that went from the battlefield to a hand,
/// whoever returned it. The subject is its owner, the player whose hand it went to, who discards (CR 701.9a); a token too, which
/// is in the hand for a moment before it ceases to exist (CR 111.7).
fn a_permanent_is_returned_to_a_hand(q: &dyn Query, _source: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::ZoneChange { old, from, to, .. } if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Hand) => {
            Fired::about(Target::Player(q.obj(old).owner))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, a_permanent_is_returned_to_a_hand),
        effects::that_player_discards_a_card,
        "Whenever a permanent is returned to a player's hand, that player discards a card.",
    )],
    ..oracle::WARPED_DEVOTION
};
