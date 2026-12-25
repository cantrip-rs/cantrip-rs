use cantrip_api::*;
use cantrip_mechanics::{copy, statics, triggers};
use cantrip_oracle as oracle;

/// "An instant or sorcery spell that targets only a single creature you control" (CR 115.1): judged of the creature as the spell is
/// cast (`triggers::spell_cast_targeting_only_one_permanent`).
fn instant_or_sorcery_targeting_only_one_creature_you_control(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let (spell, player, only) = triggers::spell_cast_targeting_only_one_permanent(q, event)?;
    let you = q.controller(source);
    let chars = q.chars(spell);
    let yours = player == you && (chars.is(CardType::Instant) || chars.is(CardType::Sorcery));
    if !yours || !q.chars(only).is(CardType::Creature) || q.controller(only) != you {
        return None;
    }
    Fired::about(Target::Object(spell))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, instant_or_sorcery_targeting_only_one_creature_you_control),
        copy::copy_the_cast_spell,
        "Whenever you cast an instant or sorcery spell that targets only a single creature you control, copy that spell. You may choose new targets for the copy.",
    )],
    opening_hand: Some(statics::BEGIN_ON_THE_BATTLEFIELD),
    ..oracle::LEYLINE_OF_RESONANCE
};
