use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Lord of Extinction's power and toughness are each equal to the number of cards in all graveyards" (CR 604.3): in every
/// zone, its own card counted while it is in a graveyard; tokens are not cards.
fn power_and_toughness_are_cards_in_all_graveyards(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let count = state.seats().flat_map(|player| state.graveyard_cards(player)).count() as i32;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_cards_in_all_graveyards,
        "Lord of Extinction's power and toughness are each equal to the number of cards in all graveyards.",
    )
    .lost_pt(0, 0)],
    ..oracle::LORD_OF_EXTINCTION
};
