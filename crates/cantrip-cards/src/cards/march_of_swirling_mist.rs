use cantrip_api::*;
use cantrip_mechanics::exile_for_less::exile_cards_from_hand_for_two_less_each;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Any number of blue cards from your hand": the color word read through this spell's words (CR 612).
fn blue_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

/// "As an additional cost to cast this spell, you may exile any number of blue cards from your hand. This spell costs {2} less to
/// cast for each card exiled this way" (CR 601.2b, 601.2f, 118.7a): `blue_card` is the part's filter.
static EXILE_FOR_LESS: pay::PayRule = exile_cards_from_hand_for_two_less_each(|_, _| "Exile any number of blue cards from your hand".into());

/// "Up to X target creatures phase out." (CR 601.2c, 702.26b): X is the one announced, whatever was paid; those still legal phase out
/// together (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::COUNTED)], effects::target_creature_phases_out),
    additional_cost: Some(Cost { parts: pay::PayParts::one_filtered(&EXILE_FOR_LESS, 0, blue_card), ..Cost::NONE }),
    ..oracle::MARCH_OF_SWIRLING_MIST
};
