use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "A creature you control with power greater than its base power deals combat damage to a player" (CR 510.2, 603.2): the damage
/// dealt by a creature you control whose power is above its base power as it dealt it (`Chars::power_above_base`).
fn creature_you_control_with_power_above_base_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source: from, .. } = event else { return None };
    if !q.chars(*from).power_above_base() {
        return None;
    }
    triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::target_creature_gets::<2, 0>,
            "When Ms. Marvel enters, target creature gets +2/+0 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            when_asked(EventMask::DAMAGE, creature_you_control_with_power_above_base_deals_combat_damage_to_player),
            |g, item| effects::draw(g, item, 1),
            "Whenever a creature you control with power greater than its base power deals combat damage to a player, draw a card. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1),
    ],
    ..oracle::MS_MARVEL_ELASTIC_ALLY
};
