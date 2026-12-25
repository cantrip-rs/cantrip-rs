use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Two red cards": a card with the color this spell's text names (CR 105.2, 612.2).
fn red_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Red))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::untap_attackers_then_add_combat_and_main_phases),
    // "You may exile two red cards from your hand rather than pay this spell's mana cost" (CR 118.9).
    ways: &[way(exile_from_hand(2, red_card), ZoneKind::Hand, "Exile two red cards from your hand")],
    ..oracle::FURY_OF_THE_HORDE
};
