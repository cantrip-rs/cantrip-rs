use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a source you control deals 5 or more damage to a player, draw a card." (CR 120.2, 603.2c): what one
/// source its controller controlled as it dealt it (`Event::Damage::controller`) deals one player at one time, its parts added up
/// (`sums_at_least`: combat damage and damage redirected to that player along with it, say), each source its own (`batch_by_data` on
/// the source), as its 2021-07-23 ruling says. The player may be you.
fn a_source_you_control_deals_damage_to_a_player(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(player), amount, controller, .. } if *controller == me.controller => {
            Some(Fired { subject: Target::Player(*player), data: [*amount, source.0] })
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, a_source_you_control_deals_damage_to_a_player),
        effects::draw_a_card,
        "Whenever a source you control deals 5 or more damage to a player, draw a card.",
    )
    .sums_at_least(5)
    .batch_by_data()],
    ..oracle::DRAGONBORN_CHAMPION
};
