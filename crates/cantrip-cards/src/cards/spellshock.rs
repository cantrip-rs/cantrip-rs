use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This enchantment deals 2 damage to that player." (CR 120.3a): the caster, whoever they are, its controller included.
fn two_damage_to_the_caster(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER,
        two_damage_to_the_caster,
        "Whenever a player casts a spell, this enchantment deals 2 damage to that player.",
    )],
    ..oracle::SPELLSHOCK
};
