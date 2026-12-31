use cantrip_api::*;
use cantrip_mechanics::exile_for_less::exile_cards_from_hand_for_two_less_each;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Any number of black cards from your hand": the color word read through this spell's words (CR 612).
fn black_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Black))
}

/// "As an additional cost to cast this spell, you may exile any number of black cards from your hand. This spell costs {2} less to
/// cast for each card exiled this way" (CR 601.2b, 601.2f, 118.7a): `black_card` is the part's filter.
static EXILE_FOR_LESS: pay::PayRule = exile_cards_from_hand_for_two_less_each(|_, _| "Exile any number of black cards from your hand".into());

/// "March of Wretched Sorrow deals X damage to target creature or planeswalker and you gain X life." (CR 120.3, 119.3, 107.3a): X is
/// the one announced, whatever was paid. An illegal target and the spell does nothing (CR 608.2b).
fn damage_and_gain_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_gain_life(g, item, item.x, item.x as i32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], damage_and_gain_x),
    additional_cost: Some(Cost { parts: pay::PayParts::one_filtered(&EXILE_FOR_LESS, 0, black_card), ..Cost::NONE }),
    ..oracle::MARCH_OF_WRETCHED_SORROW
};
