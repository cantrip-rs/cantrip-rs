use cantrip_api::*;
use cantrip_mechanics::{effects, escape, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature with flying an opponent controls" (CR 115.1, 702.9): a creature on the battlefield that an opponent of its
/// controller's controls and that has flying as the layers give it.
fn creature_with_flying_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.controller(id) != asker.controller && targets::has_flying_creature(q, id))
}

pub static CREATURE_WITH_FLYING_AN_OPPONENT_CONTROLS: TargetSpec = target(creature_with_flying_an_opponent_controls);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::this_deals_damage_equal_to_its_power_to_first_target,
        "When this creature enters, it deals damage equal to its power to target creature with flying an opponent controls.",
    )
    .targets(&[CREATURE_WITH_FLYING_AN_OPPONENT_CONTROLS])],
    ways: &[escape::way(mana("{3}{G}{G}"), 4, "Escape—{3}{G}{G}, Exile four other cards from your graveyard")],
    enters: Some(escape::escapes_with::<3>),
    ..oracle::CHAINWEB_ARACNIR
};
