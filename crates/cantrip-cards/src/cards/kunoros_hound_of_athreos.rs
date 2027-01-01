use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creature cards in graveyards can't enter the battlefield" (CR 101.2): anyone's, by any effect or rule, the card judged
/// as it exists in the graveyard (the rulings, 2020-01-24).
fn no_creature_cards_from_graveyards(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    !(q.obj(card).zone.is(ZoneKind::Graveyard) && q.chars(card).is(CardType::Creature))
}

/// "Players can't cast spells from graveyards" (CR 101.2, 601.3): anyone's. Playing a land from one is not casting, and a
/// card exiled from one is cast from exile (the rulings).
fn no_casting_from_graveyards(_: &dyn Query, _: &Asker, _: PlayerId, from: Zone) -> bool {
    !from.is(ZoneKind::Graveyard)
}

pub static CARD: CardDef = CardDef {
    enter_rules: &[no_creature_cards_from_graveyards],
    cast_rules: &[no_casting_from_graveyards],
    ..oracle::KUNOROS_HOUND_OF_ATHREOS
};
