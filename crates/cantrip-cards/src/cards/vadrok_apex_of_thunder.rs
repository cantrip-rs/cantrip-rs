use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets};
use cantrip_oracle as oracle;

/// "Target noncreature card with mana value 3 or less from your graveyard" (CR 115.1, 202.3): a land card is one, though
/// it can't then be cast.
fn noncreature_card_with_mana_value_3_or_less_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard_with_mana_value_at_most(q, asker, t, &[], 3)
        && matches!(t, Target::Object(id) if !q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{1}{W/U}{R}{R}"), "Mutate {1}{W/U}{R}{R}")],
    abilities: &[triggered(
        mutate::THIS_MUTATES,
        |g, item| effects::may_cast_first_target(g, item, Some(ManaCost::ZERO), false, ExileInstead::Never),
        "Whenever this creature mutates, you may cast target noncreature card with mana value 3 or less from your graveyard without paying its mana cost.",
    )
    .targets(&[target(noncreature_card_with_mana_value_3_or_less_in_your_graveyard)])],
    ..oracle::VADROK_APEX_OF_THUNDER
};
