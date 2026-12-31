use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target land that player controls" (CR 115.1, 603.3d): a land under the control of the opponent who was dealt the damage.
fn land_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id) && q.chars(id).is(CardType::Land))
}

pub static CARD: CardDef = CardDef {
    // "Whenever this creature deals 6 or more damage to an opponent" (CR 120.2, 603.2c): any damage, combat or not, this creature deals one
    // opponent at one time, its amounts (`damage_amount`) added up (`sums_at_least`). The opponent is the subject, "that player".
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        effects::destroy_first_target,
        "Whenever this creature deals 6 or more damage to an opponent, destroy target land that player controls.",
    )
    .damage_amount()
    .sums_at_least(6)
    .targets(&[target(land_that_player_controls)])],
    ..oracle::DEUS_OF_CALAMITY
};
