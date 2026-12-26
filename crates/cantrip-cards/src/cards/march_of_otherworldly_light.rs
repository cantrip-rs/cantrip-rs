use cantrip_api::*;
use cantrip_mechanics::exile_for_less::exile_cards_from_hand_for_two_less_each;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Any number of white cards from your hand": the color word read through this spell's words (CR 612).
fn white_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::White))
}

/// "As an additional cost to cast this spell, you may exile any number of white cards from your hand. This spell costs {2} less
/// to cast for each card exiled this way" (CR 601.2b, 601.2f, 118.7a): `white_card` is the part's filter.
static EXILE_FOR_LESS: pay::PayRule = exile_cards_from_hand_for_two_less_each(|_, _| "Exile any number of white cards from your hand".into());

/// "Target artifact, creature, or enchantment with mana value X or less" (CR 107.3a, 202.3): X is announced before the
/// target is chosen (`late_targets`) and judged again as the spell resolves (CR 608.2b). Before it is announced, every
/// artifact, creature and enchantment is allowed, since some X would allow it.
fn artifact_creature_or_enchantment_with_mana_value_x_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::artifact_creature_or_enchantment_filter(q, asker, t)
        && t.object().is_some_and(|id| targets::mana_value_is_x_or_less(q, id))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(artifact_creature_or_enchantment_with_mana_value_x_or_less)], effects::exile_first_target),
    late_targets: true,
    additional_cost: Some(Cost { parts: pay::PayParts::one_filtered(&EXILE_FOR_LESS, 0, white_card), ..Cost::NONE }),
    ..oracle::MARCH_OF_OTHERWORLDLY_LIGHT
};
