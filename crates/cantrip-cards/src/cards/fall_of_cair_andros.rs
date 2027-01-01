use cantrip_api::*;
use cantrip_mechanics::{amass, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls is dealt excess noncombat damage" (CR 120.10, 603.2c): the excess every source of one
/// event dealt it together (`recipient_excess`), once for each creature however many sources (`data[1]` tells them apart). The
/// excess is data[0].
fn an_opponents_creature_dealt_excess_noncombat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { target: Target::Object(creature), kind, recipient_excess, .. }
            if !kind.is_combat()
                && kind.dealt_to_creature()
                && *recipient_excess > 0
                && q.state().opponents(me.controller).any(|p| p == q.controller(*creature)) =>
        {
            Some(Fired { subject: Target::Object(*creature), data: [*recipient_excess, creature.0] })
        }
        _ => None,
    }
}

/// "Amass Orcs X, where X is that excess damage." (CR 701.47a)
fn amass_orcs_for_the_excess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    amass::amass(g, item.controller, item.object, &tokens::ORC_ARMY, Subtype::Orc, item.data[0] as i32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, an_opponents_creature_dealt_excess_noncombat_damage),
            amass_orcs_for_the_excess,
            "Whenever a creature an opponent controls is dealt excess noncombat damage, amass Orcs X, where X is that excess damage.",
        )
        .once_per_batch()
        .batch_by_data(),
        ability(cost("{7}{R}"), effects::damage_first_target::<7>, "{7}{R}: This enchantment deals 7 damage to target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::FALL_OF_CAIR_ANDROS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];
