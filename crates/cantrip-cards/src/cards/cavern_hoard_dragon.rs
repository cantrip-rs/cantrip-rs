use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT};
use cantrip_oracle as oracle;

/// The number of artifacts `player` controls, as the layers make them (CR 109.4, 613.1d).
fn artifacts_of(q: &dyn Query, player: PlayerId) -> u32 {
    q.permanents_of(player).into_iter().filter(|&id| q.chars(id).is(CardType::Artifact)).count() as u32
}

/// "This spell costs {X} less to cast, where X is the greatest number of artifacts an opponent controls" (CR 601.2f): the count of
/// the one opponent who controls the most, not a sum, and off the generic mana only.
fn cheaper_by_the_greatest_hoard(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(q.state().opponents(player).map(|opponent| artifacts_of(q, opponent)).max().unwrap_or(0))
}

/// "You create a Treasure token for each artifact that player controls" (CR 111.10a, 608.2h): the player dealt the damage, their
/// artifacts counted as the ability resolves.
fn treasure_for_each_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        let n = artifacts_of(g, player);
        tokens::create_by_rule(g, item.controller, &tokens::TREASURE, n, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cheaper_by_the_greatest_hoard],
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        treasure_for_each_artifact,
        "Whenever this creature deals combat damage to a player, you create a Treasure token for each artifact that player controls.",
    )],
    ..oracle::CAVERN_HOARD_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
