use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target land that player controls" (CR 115.1, 603.3d): a land under the control of the trigger's subject, the player this
/// creature dealt damage to (`targets::controlled_by_that_player`). Mana Skimmer is the only card that names it.
fn land_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id) && q.chars(id).is(CardType::Land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage_to_a_player),
        effects::tap_and_keep_tapped,
        "Whenever this creature deals damage to a player, tap target land that player controls. That land doesn't untap during its controller's next untap step.",
    )
    .targets(&[target(land_that_player_controls)])],
    ..oracle::MANA_SKIMMER
};
