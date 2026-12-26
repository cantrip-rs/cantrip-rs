use cantrip_api::*;
use cantrip_mechanics::{redirection, targets};
use cantrip_oracle as oracle;

/// The next X damage to the first target is dealt to the second (CR 107.3a, 614.9).
fn maneuver(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    redirection::next_damage_to_first_target_is_dealt_to_second(g, item, item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE_PLANESWALKER_OR_PLAYER, targets::CREATURE_PLANESWALKER_OR_PLAYER_OTHER_THAN_THOSE_CHOSEN],
        maneuver,
    ),
    granted_replacements: &[redirection::next_damage(redirection::to_whom_it_names,
        "The next X damage that would be dealt to target creature, planeswalker, or player this turn is dealt to another target creature, planeswalker, or player instead.")],
    ..oracle::CAPTAINS_MANEUVER
};
