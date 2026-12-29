use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "An instant or sorcery card" (CR 109.3): what the card is in the graveyard; that it is your graveyard is the cost's own part.
fn instant_or_sorcery(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Instant) || q.chars(id).is(CardType::Sorcery)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(exile_from_graveyard_of(1, instant_or_sorcery)),
        effects::plus_one_counter_on_this,
        "{T}, Exile an instant or sorcery card from your graveyard: Put a +1/+1 counter on this creature.",
    )],
    ..oracle::TOME_SHREDDER
};
