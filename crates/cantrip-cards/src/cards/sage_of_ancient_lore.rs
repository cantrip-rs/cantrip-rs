use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers, werewolves};
use cantrip_oracle as oracle;

/// "The total number of cards in all players' hands" (CR 604.3, 613.4a): every player still in the game, its controller too.
fn power_and_toughness_are_cards_in_all_hands(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let cards = state.seats().map(|p| state.zone(Zone::hand(p)).len() as i32).sum();
    chars.power = Some(cards);
    chars.toughness = Some(cards);
}

pub static BACK: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_cards_in_all_hands,
        "Werewolf of Ancient Hunger's power and toughness are each equal to the total number of cards in all players' hands.",
    )
    .lost_pt(0, 0)],
    abilities: &[werewolves::TRANSFORM_AFTER_TWO_SPELLS],
    ..oracle::WEREWOLF_OF_ANCIENT_HUNGER
};

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_and_toughness_are_cards_in_your_hand,
        "Sage of Ancient Lore's power and toughness are each equal to the number of cards in your hand.",
    )
    .lost_pt(0, 0)],
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::draw_a_card, "When this creature enters, draw a card."),
        werewolves::TRANSFORM_AFTER_NO_SPELLS,
    ],
    back: Some(&BACK),
    ..oracle::SAGE_OF_ANCIENT_LORE
};
