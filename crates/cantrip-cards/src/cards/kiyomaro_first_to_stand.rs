use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, power_and_toughness_are_cards_in_your_hand};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "As long as you have four or more cards in hand, Kiyomaro has vigilance" (CR 613.1f, layer 6, 604.2): only the source, and only
/// while its controller's hand holds four or more cards; the layers ask again, so it turns on and off with the hand.
fn itself_with_four_or_more_cards_in_hand(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().zone(Zone::hand(q.controller(source))).len() >= 4
}

/// "If you have seven or more cards in hand" (CR 603.4): asked as Kiyomaro deals damage and again as the ability resolves.
fn seven_or_more_cards_in_hand(q: &dyn Query, asker: &Asker) -> bool {
    cantrip_mechanics::cards_in_hand(q, asker.controller) >= 7
}

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
            Layer::PtDefine,
            power_and_toughness_are_cards_in_your_hand,
            "Kiyomaro's power and toughness are each equal to the number of cards in your hand.",
        )
        .lost_pt(0, 0),
        static_ability(
            Layer::Ability,
            itself_with_four_or_more_cards_in_hand,
            have_vigilance,
            "As long as you have four or more cards in hand, Kiyomaro has vigilance.",
        ),
    ],
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage),
        effects::gain_life_amount::<7>,
        "Whenever Kiyomaro deals damage, if you have seven or more cards in hand, you gain 7 life.",
    )
    .sums_per_subject()
    .condition(seven_or_more_cards_in_hand)],
    ..oracle::KIYOMARO_FIRST_TO_STAND
};
