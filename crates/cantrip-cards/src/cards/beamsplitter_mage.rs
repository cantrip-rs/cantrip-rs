use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

/// "[You control] other creatures": other than the Mage, which the text names as "this creature", whatever the spell targets by now.
fn another_creature_of(q: &dyn Query, mage: ObjectId, player: PlayerId, t: Target) -> bool {
    matches!(t, Target::Object(id) if id != mage && q.chars(id).is(CardType::Creature) && q.obj(id).zone.is(ZoneKind::Battlefield) && q.controller(id) == player)
}

/// "Whenever you cast an instant or sorcery spell that targets only this creature, if you control one or more other creatures that
/// spell could target" (CR 603.4): what the spell could target is judged by its own words and the creatures' hexproof, shroud,
/// protection (CR 702.11b, 702.16b, 702.18a), as the spell is cast and again as the ability resolves.
fn aimed_at_only_this_with_another_to_aim_at(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (spell, player, only) = triggers::spell_cast_targeting_only_one_permanent(q, event)?;
    let chars = q.chars(spell);
    let yours = player == me.controller && (chars.is(CardType::Instant) || chars.is(CardType::Sorcery));
    let fires = yours && only == me.source && copy::could_target_one(q, spell, |q, t| another_creature_of(q, me.source, me.controller, t));
    fires.then_some(Target::Object(spell)).and_then(Fired::about)
}

fn copy_for_one_of_those(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::copy_choosing_one_it_could_target(g, item, |q, t| another_creature_of(q, item.object, item.controller, t))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, aimed_at_only_this_with_another_to_aim_at),
        copy_for_one_of_those,
        "Whenever you cast an instant or sorcery spell that targets only this creature, if you control one or more other creatures that spell could target, choose one of those creatures. Copy that spell. The copy targets the chosen creature.",
    )],
    ..oracle::BEAMSPLITTER_MAGE
};
