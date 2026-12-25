use cantrip_api::*;
use cantrip_mechanics::{effects, forecast, triggers, untapped_creature_you_control};
use cantrip_oracle as oracle;

/// "Untapped white and/or blue creatures you control" as the permanents a cost taps (CR 118.3): white, blue or both (CR 105.2),
/// the color words read through this card's text (CR 612.2). One that came under your control this turn may be tapped (CR 302.6
/// is about {T}, the ruling).
fn untapped_white_or_blue_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let (colors, words) = (q.chars(id).colors, q.words(asker.source));
    untapped_creature_you_control(q, asker, id) && (colors.has(words.color(Color::White)) || colors.has(words.color(Color::Blue)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::untap_all_creatures_you_control, "When this creature enters, untap all creatures you control."),
        forecast::ability(
            "Forecast \u{2014} Tap two untapped white and/or blue creatures you control, Reveal this card from your hand: Draw a card. (Activate only during your upkeep and only once each turn.)",
            Cost::tap_untapped(2, untapped_white_or_blue_creature_you_control),
            &[],
            effects::draw_a_card,
        ),
    ],
    ..oracle::SKY_HUSSAR
};
