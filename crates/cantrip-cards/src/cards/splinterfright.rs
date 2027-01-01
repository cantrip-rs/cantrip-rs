use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Splinterfright's power and toughness are each equal to the number of creature cards in your graveyard." (CR 604.3, 613.4a):
/// characteristic-defining, so it applies in every zone, and in the graveyard it counts itself (the ruling).
fn power_and_toughness_are_creature_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let count = statics::card_type_cards_in_your_graveyard(q, source, CardType::Creature) as i32;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_creature_cards_in_your_graveyard,
        "Splinterfright's power and toughness are each equal to the number of creature cards in your graveyard.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(triggers::YOUR_UPKEEP, effects::you_mill::<2>, "At the beginning of your upkeep, mill two cards.")],
    ..oracle::SPLINTERFRIGHT
};
