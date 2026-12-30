use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "That player" is the opponent who cast it, the trigger's subject (CR 603.2, 120.3).
fn one_damage_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::opponent_casts_creature_spell),
        one_damage_to_that_player,
        "Whenever an opponent casts a creature spell, this enchantment deals 1 damage to that player.",
    )],
    ..oracle::AETHER_STING
};
