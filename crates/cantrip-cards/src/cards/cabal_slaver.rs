use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Goblin deals combat damage to a player" (CR 510.2, 603.2): `triggers::a_subtype_deals_combat_damage_to_a_player` of the
/// Goblin, about the player dealt the damage, who discards (CR 701.9a), and not about the Goblin.
fn a_goblin_deals_combat_damage_to_a_player(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::a_subtype_deals_combat_damage_to_a_player::<{ lands::sub(Subtype::Goblin) }>(q, source, event)?;
    let Event::Damage { target, .. } = event else { return None };
    Fired::about(*target)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, a_goblin_deals_combat_damage_to_a_player),
        effects::that_player_discards_a_card,
        "Whenever a Goblin deals combat damage to a player, that player discards a card.",
    )],
    ..oracle::CABAL_SLAVER
};
