use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

fn red_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Red))
}

/// "Cave-In deals 2 damage to each creature and each player." (CR 120.3, 608.2): all at once.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::damage_each_creature_and_player::<2>),
    // You may exile a red card from your hand rather than pay this spell's mana cost (CR 118.9).
    ways: &[way(exile_from_hand(1, red_card), ZoneKind::Hand, "Exile a red card from your hand")],
    ..oracle::CAVE_IN
};
