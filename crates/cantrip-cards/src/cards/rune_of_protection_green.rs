use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_mechanics::triggers::cycling;
use cantrip_oracle as oracle;

/// "{W}: The next time a green source of your choice would deal damage to you this turn, prevent that damage." (CR 609.7a, 615.8).
fn next_time_green_source_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_time_source_of_colors_would_damage_you::<GREEN>(g, item)?;
    Ok(())
}

const GREEN: u8 = ColorSet::of(Color::Green).0;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{W}"),
            next_time_green_source_choice,
            "{W}: The next time a green source of your choice would deal damage to you this turn, prevent that damage.",
        ),
        cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
    ],
    granted_preventions: &[GrantedPreventionDef {
        hint: "{W}: The next time a green source of your choice would deal damage to you this turn, prevent that damage.",
        damage: "damage",
        of_it: None,
        applies: prevention::from_chosen_source_of_colors::<GREEN>,
        portion: None,
        then: None,
        gain_prevented: false,
        text: "The next time a green source of your choice would deal damage to you this turn, prevent that damage.",
    }],
    ..oracle::RUNE_OF_PROTECTION_GREEN
};
