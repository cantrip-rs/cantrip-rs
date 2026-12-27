use cantrip_api::*;
use cantrip_mechanics::{devoid, tokens, triggers};
use cantrip_oracle as oracle;

/// "When you cast this spell and when this creature dies" (CR 603.2, 601.2i, 700.4): one triggered ability with two events, each
/// making one Spawn. The cast event is read on the stack and the death on the battlefield, so the ability functions in both
/// (CR 113.6b, 113.6k), as its words say.
fn when_you_cast_this_spell_or_this_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::cast_this_spell(q, source, event).or_else(|| triggers::this_dies(q, source, event))
}

/// "When you cast this spell and when this creature dies, create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this
/// token: Add {C}."": the same effect on both events (CR 111.1), in one ability.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        when(EventMask(EventMask::SPELL_CAST.0 | EventMask::ZONE_CHANGE.0), when_you_cast_this_spell_or_this_dies)
            .functions_in(ON_THE_STACK.union(ON_THE_BATTLEFIELD)),
        tokens::create_an_eldrazi_spawn,
        "When you cast this spell and when this creature dies, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::ELDRAZI_REPURPOSER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
