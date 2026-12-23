use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(cantrip_mechanics::lands::enters_tapped_unless_you_control::<{ cantrip_mechanics::lands::sub(Subtype::Swamp) }>),
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        ability(cost("{1}{B}{B}, {T}"), effects::draw_a_card_then_lose_life_equal_to_cards_in_hand, "{1}{B}{B}, {T}: Draw a card, then you lose life equal to the number of cards in your hand."),
    ],
    ..oracle::CASTLE_LOCTHWAIN
};
