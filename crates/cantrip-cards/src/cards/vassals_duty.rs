use cantrip_api::*;
use cantrip_mechanics::{redirection, targets};
use cantrip_oracle as oracle;

/// The next 1 damage to the target is dealt to the player who activated the ability (CR 109.5, 614.9).
fn take_the_next_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    redirection::next_damage_to_first_target(g, item, Target::Player(item.controller), 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}"), take_the_next_one,
        "{1}: The next 1 damage that would be dealt to target legendary creature you control this turn is dealt to you instead.")
        .targets(&[targets::LEGENDARY_CREATURE_YOU_CONTROL])],
    granted_replacements: &[redirection::next_damage(redirection::to_whom_it_names,
        "The next 1 damage that would be dealt to target legendary creature you control this turn is dealt to you instead.")],
    ..oracle::VASSALS_DUTY
};
