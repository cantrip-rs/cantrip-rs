use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature card with mana value X or less from your graveyard, where X is the amount of damage this creature dealt
/// to that player" (CR 115.1, 202.3): the amount is the one the ability triggered on (`Query::event_data`), fixed, and a
/// card in a graveyard with {X} in its cost has X of 0 (CR 202.3e).
fn creature_card_with_mana_value_at_most_the_damage(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && t.object().is_some_and(|card| q.mana_value(card) <= q.event_data()[0])
}

/// Vigilance and trample are core keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::deals_combat_damage_to_player_subject),
        effects::may_return_first_target_to_battlefield,
        "Whenever this creature deals combat damage to a player, you may return target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of damage this creature dealt to that player.",
    )
    .targets(&[target(creature_card_with_mana_value_at_most_the_damage)])],
    ..oracle::VENERABLE_WARSINGER
};
