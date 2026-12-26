use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature attacks or blocks" (CR 508.1m, 509.1i, 603.2): any player's creature, declared as either.
fn a_creature_attacks_or_blocks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::a_creature_attacks(q, me, event).or_else(|| triggers::a_creature_blocks(q, me, event))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask(EventMask::ATTACKS.0 | EventMask::BLOCKS.0), a_creature_attacks_or_blocks),
        effects::damage_that_creature::<2>,
        "Whenever a creature attacks or blocks, this enchantment deals 2 damage to it.",
    )],
    ..oracle::POWERSTONE_MINEFIELD
};
