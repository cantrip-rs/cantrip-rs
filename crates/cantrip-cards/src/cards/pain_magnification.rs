use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever an opponent is dealt 3 or more damage by a single source" (CR 120.2, 603.2c): the damage one source deals one opponent at
/// one time, its parts added up (`sums_at_least`: combat damage and damage redirected to that player along with it, say), each source
/// its own (`batch_by_data` on the source), so two creatures dealing 2 each do not trigger it. `when_dealt_damage` would add those two
/// together, which is why this condition is its own. The opponent is the subject, "that player".
fn a_source_deals_damage_to_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(player), amount, .. } if q.state().opponents(me.controller).any(|o| o == *player) => {
            Some(Fired { subject: Target::Player(*player), data: [*amount, source.0] })
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, a_source_deals_damage_to_an_opponent),
        effects::that_player_discards_a_card,
        "Whenever an opponent is dealt 3 or more damage by a single source, that player discards a card.",
    )
    .sums_at_least(3)
    .batch_by_data()],
    ..oracle::PAIN_MAGNIFICATION
};
