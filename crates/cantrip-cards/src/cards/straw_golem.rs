use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When an opponent casts a creature spell, sacrifice this creature." A cast trigger (CR 603.2, 601.2i) about an opponent's
/// spell: it goes on the stack above that spell, so the Golem is gone before the creature spell resolves. Sam Kirk,
/// Xenoanthropologist prints the same opponent-cast condition.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::opponent_casts_creature_spell),
        effects::sacrifice_self,
        "When an opponent casts a creature spell, sacrifice this creature.",
    )],
    ..oracle::STRAW_GOLEM
};
