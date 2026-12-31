use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature deals 6 or more damage to an opponent" (CR 120.2, 603.2c): any damage, combat or not, this creature deals one
/// opponent at one time, its parts added up (`sums_at_least`). The opponent is the subject, "that player".
fn this_deals_damage_to_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(player), amount, .. }
            if *source == me.source && q.state().opponents(me.controller).any(|o| o == *player) =>
        {
            Some(Fired { subject: Target::Player(*player), data: [*amount, 0] })
        }
        _ => None,
    }
}

/// "Target land that player controls" (CR 115.1, 603.3d): a land under the control of the opponent who was dealt the damage.
fn land_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id) && q.chars(id).is(CardType::Land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, this_deals_damage_to_an_opponent),
        effects::destroy_first_target,
        "Whenever this creature deals 6 or more damage to an opponent, destroy target land that player controls.",
    )
    .sums_at_least(6)
    .targets(&[target(land_that_player_controls)])],
    ..oracle::DEUS_OF_CALAMITY
};
