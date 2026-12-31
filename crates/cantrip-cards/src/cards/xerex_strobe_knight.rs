use cantrip_api::*;
use cantrip_mechanics::{history, tokens};
use cantrip_oracle as oracle;

/// "Create a 2/2 white and blue Knight creature token with vigilance." (CR 111.1, 702.20): one token under the ability's
/// controller's control. Xerex's ability is a {T} cost, so Xerex is tapped as it is paid.
fn create_a_white_and_blue_knight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::KNIGHT_WHITE_BLUE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{T}: Create a 2/2 white and blue Knight creature token with vigilance. Activate only if you've cast two or more spells this turn."
        ability(TAP, create_a_white_and_blue_knight, "{T}: Create a 2/2 white and blue Knight creature token with vigilance. Activate only if you've cast two or more spells this turn.")
            .condition(|q, asker| history::cast_two_or_more_spells_this_turn(q.history(), asker.controller)),
    ],
    ..oracle::XEREX_STROBE_KNIGHT
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT_WHITE_BLUE];
