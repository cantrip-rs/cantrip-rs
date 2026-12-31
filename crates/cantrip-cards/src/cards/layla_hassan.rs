use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "When Layla Hassan enters and whenever one or more Assassins you control deal combat damage to a player" is one ability
/// with two trigger conditions (CR 603.2): her own entering, or the damage, one trigger for each player damaged.
fn enters_or_assassins_hit_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event)
        .or_else(|| triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Assassin) }>(q, me, event))
}

/// "Target historic card from your graveyard" (CR 700.6, 115.1): an artifact, legendary, or Saga card.
fn historic_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::any_card_in_your_graveyard(q, asker, t) && matches!(t, Target::Object(id) if triggers::is_historic(q, id))
}

/// First strike is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::DAMAGE.0), enters_or_assassins_hit_a_player),
        effects::return_first_target_to_hand,
        "When Layla Hassan enters and whenever one or more Assassins you control deal combat damage to a player, return target historic card from your graveyard to your hand.",
    )
    .sums_per_subject()
    .targets(&[target(historic_card_in_your_graveyard)])],
    ..oracle::LAYLA_HASSAN
};
