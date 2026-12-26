use cantrip_api::*;
use cantrip_mechanics::{redirection, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}"), redirection::next_one_damage_to_first_target_is_dealt_to_this,
        "{W}: The next 1 damage that would be dealt to target white creature this turn is dealt to Daughter of Autumn instead.")
        .targets(&[targets::creature_of_color::<{ Color::White as u8 }>()])],
    granted_replacements: &[redirection::next_damage(redirection::to_whom_it_names,
        "The next 1 damage that would be dealt to target white creature this turn is dealt to Daughter of Autumn instead.")],
    ..oracle::DAUGHTER_OF_AUTUMN
};
