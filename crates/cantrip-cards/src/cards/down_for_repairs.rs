use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

/// "Destroy up to one target Attraction that player controls" (CR 115.1, 718.2): a permanent with the Attraction artifact type
/// (CR 205.3g) under the control of the player the first target chose, judged again as the spell resolves (CR 608.2b).
fn attraction_the_first_target_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    q.is_on_battlefield(id) && q.chars(id).has_subtype(Subtype::Attraction) && targets::controlled_by_the_first_target_player(q, id)
}

/// "Target opponent reveals their hand. You choose a nonland card from it. That player discards that card. Destroy up to one target
/// Attraction that player controls." (CR 701.9a, 701.8a): the discard comes first, then the Attraction is destroyed if one was chosen
/// and is still a legal target.
fn discard_a_nonland_then_destroy_an_attraction(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::target_opponent_discards_chosen_nonland(g, item)?;
    cantrip_mechanics::destroy_target(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef {
        targets: &[targets::OPPONENT, up_to_one(attraction_the_first_target_player_controls)],
        effect: discard_a_nonland_then_destroy_an_attraction,
    }),
    ..oracle::DOWN_FOR_REPAIRS
};
