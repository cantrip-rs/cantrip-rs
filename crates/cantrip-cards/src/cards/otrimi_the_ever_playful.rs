use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, return target creature card with mutate from your graveyard to your
/// hand" (CR 115.1, 702.140a): one that has mutate now, so none where cards in graveyards lose all abilities (CR 613.1f).
fn creature_card_with_mutate_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.chars(id).keywords.has(Keyword::Mutate))
}

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{1}{B}{G}{U}"), "Mutate {1}{B}{G}{U}")],
    abilities: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, effects::return_first_target_to_hand, "Whenever this creature deals combat damage to a player, return target creature card with mutate from your graveyard to your hand.")
        .targets(&[target(creature_card_with_mutate_in_your_graveyard)])],
    ..oracle::OTRIMI_THE_EVER_PLAYFUL
};
