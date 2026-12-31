use cantrip_api::*;
use cantrip_mechanics::partner_with;
use cantrip_oracle as oracle;

/// "You may play lands and cast noncreature spells from among cards you exiled that have fetch counters on them" (CR 305.1, 601.3):
/// Haldan's controller, any card in exile with a fetch counter, whoever owns it and however long before Haldan entered it was exiled
/// (the rulings). A land that is also a creature is played, not cast. A creature card's noncreature Adventure is asked about as the
/// spell it would be, and is allowed (the rulings), and so is the land back of a modal double-faced one, as the land it would be
/// played as (CR 712.9). Who exiled the card is read from who put its fetch counter on it: every
/// instruction that puts one exiles the card too, so they are the same player.
fn allows(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    let chars = q.chars(card);
    player == asker.controller
        && q.obj(card).counters(CounterKind::Fetch) > 0
        && (chars.is(CardType::Land) || !chars.is(CardType::Creature))
        && q.history()
            .select(EventQuery::kind(EventMask::COUNTERS).object(card))
            .any(|r| matches!(r.event, Event::CountersPut { kind: CounterKind::Fetch, by, .. } if by == player))
}

pub static CARD: CardDef = CardDef {
    abilities: &[partner_with!(
        "Pako, Arcane Retriever",
        "Partner with Pako, Arcane Retriever (When this creature enters, target player may put Pako into their hand from their library, then shuffle.)"
    )],
    // "... and you may spend mana as though it were mana of any color to cast those spells" (CR 609.4b).
    exile_casts: &[ExileCast {
        text: "Play with a fetch counter, with mana as though of any color",
        from: ZoneKind::Exile,
        allows,
        additional: Cost::NONE,
        any_type: false,
        any_color: true,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::HALDAN_AVID_ARCANIST
};
