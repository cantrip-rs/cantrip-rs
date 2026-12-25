use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, pump, sacrifice_chosen, tokens, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

fn artifact(c: &Chars) -> bool {
    c.is(CardType::Artifact)
}

/// "Whenever Killmonger attacks, he gets +1/+0 until end of turn for each artifact defending player controls" (CR 611.2a): the
/// defending player is the one Killmonger attacks, or the controller of the planeswalker he attacks (CR 508.5), and their artifacts
/// are counted as the ability resolves (CR 608.2h).
fn gets_plus_one_for_each_artifact_defending_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    let n = artifacts_you_control(&*g, defending) as i32;
    pump(g, item.object, item.object, n, 0);
    Ok(())
}

/// "Whenever Killmonger deals combat damage to a player, that player sacrifices an artifact of their choice and you create a Treasure
/// token" (CR 701.21a): only the player dealt the damage sacrifices, choosing among their artifacts (tokens included); the
/// Treasure is made whatever they sacrificed, even nothing.
fn that_player_sacrifices_an_artifact_and_you_create_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(damaged) = item.subject {
        sacrifice_chosen(g, damaged, item.object, 1, artifact)?;
    }
    tokens::create_a_treasure(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS,
            gets_plus_one_for_each_artifact_defending_player_controls,
            "Whenever Killmonger attacks, he gets +1/+0 until end of turn for each artifact defending player controls.",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            that_player_sacrifices_an_artifact_and_you_create_a_treasure,
            "Whenever Killmonger deals combat damage to a player, that player sacrifices an artifact of their choice and you create a Treasure token.",
        ),
    ],
    ..oracle::KILLMONGER_RUTHLESS_USURPER
};
