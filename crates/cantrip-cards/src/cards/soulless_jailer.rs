use cantrip_api::*;
use cantrip_mechanics::targets::is_permanent_card;
use cantrip_oracle as oracle;

/// "Permanent cards in graveyards can't enter the battlefield." (CR 101.2, 110.4a): anyone's, by any effect or rule. The card is
/// judged as it exists there.
fn no_permanent_cards_from_graveyards(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    !(q.obj(card).zone.is(ZoneKind::Graveyard) && is_permanent_card(&q.chars(card)))
}

/// "Players can't cast noncreature spells from graveyards or exile." (CR 101.2, 601.3e): judged of the spell as it would be cast, so
/// an Adventure of a creature card is a noncreature spell, and a card cast face down is a creature spell. The zone it is cast from is
/// the one it is in as the question is asked, or, once it is on the stack, the one it was cast from.
fn no_noncreature_spells_from_graveyards_or_exile(q: &dyn Query, _: &Asker, _: PlayerId, spell: ObjectId) -> bool {
    let obj = q.obj(spell);
    let from = if obj.zone.is(ZoneKind::Stack) { obj.cast_from } else { Some(obj.zone.kind()) };
    !matches!(from, Some(ZoneKind::Graveyard | ZoneKind::Exile)) || q.chars(spell).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    enter_rules: &[no_permanent_cards_from_graveyards],
    spell_rules: &[no_noncreature_spells_from_graveyards_or_exile],
    ..oracle::SOULLESS_JAILER
};
