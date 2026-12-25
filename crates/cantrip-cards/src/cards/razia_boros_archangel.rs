use cantrip_api::*;
use cantrip_mechanics::{redirection, targets};
use cantrip_oracle as oracle;

/// The next 3 damage to the first target is dealt to the second (CR 614.9).
fn redirect_the_next_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    redirection::next_damage_to_first_target_is_dealt_to_second(g, item, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, redirect_the_next_three,
        "{T}: The next 3 damage that would be dealt to target creature you control this turn is dealt to another target creature instead.")
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN])],
    granted_replacements: &[redirection::next_damage(redirection::to_whom_it_names,
        "The next 3 damage that would be dealt to target creature you control this turn is dealt to another target creature instead.")],
    ..oracle::RAZIA_BOROS_ARCHANGEL
};
