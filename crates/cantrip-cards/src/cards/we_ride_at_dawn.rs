use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Legendary creature spells you cast have convoke" (CR 702.51a): a legendary creature spell this enchantment's
/// controller casts, whose cost the creatures they control may be tapped for.
fn legendary_creature_spells_you_cast_have_convoke(q: &dyn Query, source: ObjectId, caster: PlayerId, spell: ObjectId) -> PayWith {
    let chars = q.chars(spell);
    if q.controller(source) == caster && chars.is(CardType::Creature) && chars.supertypes.legendary {
        PayWith { convoke: true, ..PayWith::NONE }
    } else {
        PayWith::NONE
    }
}

/// "Whenever your commander attacks" (CR 508.1m, 903.3): a commander this ability's controller owns, whoever controls it, attacking.
fn your_commander_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.obj(*attacker).commander && q.obj(*attacker).owner == me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    grants_pay_with: &[legendary_creature_spells_you_cast_have_convoke],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, your_commander_attacks),
        tokens::create_a_mercenary,
        "Whenever your commander attacks, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\"",
    )],
    ..oracle::WE_RIDE_AT_DAWN
};

pub static EXTRA: &[&CardDef] = &[&tokens::MERCENARY];
