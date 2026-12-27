use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, triggers};
use cantrip_oracle as oracle;

/// The cast trigger resolves before the spell does, so this creature is not on the battlefield for it; when it attacks it is, and it is
/// colorless (devoid), so it gets a counter too.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL_OR_THIS_ATTACKS,
        effects::plus_one_counter_on_each_colorless_creature_you_control,
        "When you cast this spell and whenever this creature attacks, put a +1/+1 counter on each colorless creature you control.",
    )],
    ..oracle::TITANS_VANGUARD
};
