use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell that targets only Zada" (CR 603.2, 115.1).
fn instant_or_sorcery_aimed_at_only_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (spell, player, only) = triggers::spell_cast_targeting_only_one_permanent(q, event)?;
    let chars = q.chars(spell);
    let yours = player == me.controller && (chars.is(CardType::Instant) || chars.is(CardType::Sorcery));
    (yours && only == me.source).then_some(Target::Object(spell)).and_then(Fired::about)
}

/// "Copy that spell for each other creature you control that the spell could target. Each copy targets a different one of those
/// creatures" (CR 707.10d): other than Zada, whom the text names (CR 201.5), whatever the spell targets by now.
fn copy_for_each_other_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::copy_for_each_it_could_target(g, item, item.subject, |q, t| {
        matches!(t, Target::Object(id) if id != item.object && targets::permanent(q, id) && q.chars(id).is(CardType::Creature) && q.controller(id) == item.controller)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, instant_or_sorcery_aimed_at_only_this),
        copy_for_each_other_creature_you_control,
        "Whenever you cast an instant or sorcery spell that targets only Zada, copy that spell for each other creature you control that the spell could target. Each copy targets a different one of those creatures.",
    )],
    ..oracle::ZADA_HEDRON_GRINDER
};
