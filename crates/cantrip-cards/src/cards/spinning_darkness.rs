use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "The top three black cards of your graveyard" (CR 404.2, 404.3): the three black cards put there most recently, the last card
/// of the zone being the top one (the ruling); there is nothing to choose. With fewer than three black cards only those are
/// eligible, so the three the cost takes can't be taken. This card is none of them, though it be cast from the graveyard: it is on the
/// stack as the cost is paid (CR 601.2a). The color word is read through this spell's words (CR 612).
fn among_the_top_three_black_cards(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    let black = q.words(asker.source).color(Color::Black);
    let mut blacks: Vec<ObjectId> =
        q.state().graveyard_cards(asker.controller).filter(|&c| c != asker.source && q.chars(c).colors.has(black)).collect();
    blacks.reverse();
    blacks.iter().take(3).any(|&c| c == card)
}

pub static CARD: CardDef = CardDef {
    // "Spinning Darkness deals 3 damage to target nonblack creature. You gain 3 life." (CR 120.3, 119.3)
    spell: spell(&[targets::NONBLACK_CREATURE], |g, item| effects::damage_target_and_gain_life(g, item, 3, 3)),
    // "You may exile the top three black cards of your graveyard rather than pay this spell's mana cost." (CR 118.9)
    ways: &[way(exile_from_graveyard_of(3, among_the_top_three_black_cards), ZoneKind::Hand, "Exile the top three black cards of your graveyard")],
    reads_graveyard_order: true,
    ..oracle::SPINNING_DARKNESS
};
