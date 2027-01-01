use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a permanent other than this enchantment is put into a graveyard from the battlefield" (CR 603.10a): anyone's, a
/// token too.
fn another_permanent_put_into_a_graveyard(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. } if *old != source && from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) => Fired::PLAIN,
        _ => None,
    }
}

/// "When no creatures are on the battlefield" (CR 603.8).
fn no_creatures(q: &dyn Query, _: &Asker) -> bool {
    !q.state().battlefield().iter().any(|&id| q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ZONE_CHANGE, another_permanent_put_into_a_graveyard),
            effects::damage_each_creature_and_player::<1>,
            "Whenever a permanent other than this enchantment is put into a graveyard from the battlefield, this enchantment deals 1 damage to each creature and each player.",
        ),
        state_triggered(no_creatures, effects::sacrifice_self, "When no creatures are on the battlefield, sacrifice this enchantment."),
    ],
    ..oracle::LAST_LAUGH
};
