use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, tokens, triggers};
use cantrip_oracle as oracle;

/// "Instant and sorcery spells you cast cost {1} less to cast for each creature token you control" (CR 601.2f, 118.7a): the
/// count is of creature tokens its controller controls as the spell's cost is determined, a token counting whoever made it,
/// and the reduction is generic only (CR 118.7a). Magnus's own Spawn tokens count.
fn instants_and_sorceries_cost_less_for_each_creature_token(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let tokens = q.permanents_of(q.controller(source)).into_iter().filter(|&id| q.obj(id).token && q.chars(id).is(CardType::Creature)).count();
    cost_reduction::instants_and_sorceries_you_cast_cost_less_by(q, source, player, costed, tokens as u32)
}

/// "Create a 3/3 red Spawn creature token." (CR 111.1)
fn create_a_spawn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SPAWN_3_3_RED, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        create_a_spawn,
        "Blade of Magnus \u{2014} Whenever Magnus the Red deals combat damage to a player, create a 3/3 red Spawn creature token.",
    )],
    cost_changes: &[instants_and_sorceries_cost_less_for_each_creature_token],
    ..oracle::MAGNUS_THE_RED
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPAWN_3_3_RED];
