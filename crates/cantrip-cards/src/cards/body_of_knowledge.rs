use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "... power and toughness are each equal to the number of cards in your hand." (CR 604.3, 613.4a), in every zone.
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_and_toughness_are_cards_in_your_hand,
        "Body of Knowledge's power and toughness are each equal to the number of cards in your hand.",
    )
    .lost_pt(0, 0)],
    // "You have no maximum hand size." (CR 402.2, 514.1)
    play_rules: &[PlayRule::MaximumHandSize(None)],
    // "Whenever this creature is dealt damage, draw that many cards." (CR 120.2, 603.2c): what is dealt at once is one trigger.
    abilities: &[triggered(triggers::THIS_TAKES_DAMAGE, effects::draw_that_many, "Whenever this creature is dealt damage, draw that many cards.").damage_amount()],
    ..oracle::BODY_OF_KNOWLEDGE
};
