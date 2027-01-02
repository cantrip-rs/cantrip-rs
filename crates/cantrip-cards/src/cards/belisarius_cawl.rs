use cantrip_api::*;
use cantrip_mechanics::{library::{self, Rest}, tokens, untapped_artifact_you_control, untapped_creature_you_control};
use cantrip_oracle as oracle;

/// "Look at the top X cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on
/// the bottom of your library in a random order." (CR 401.5, 608.2c-d): X is the number of creatures tapped for the cost (CR 107.3a).
fn look_for_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, item.x as usize, (0, 1), true, |c| c.is(CardType::Artifact), Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP.and(Cost::tap_untapped(2, untapped_artifact_you_control)),
            tokens::create_astartes_warriors::<1>,
            "Ultima Founding \u{2014} {T}, Tap two untapped artifacts you control: Create a 2/2 white Astartes Warrior creature token with vigilance.",
        ),
        ability(
            TAP.and(tap_x_untapped(untapped_creature_you_control)),
            look_for_an_artifact,
            "Master of Machines \u{2014} {T}, Tap X untapped creatures you control: Look at the top X cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::BELISARIUS_CAWL
};

pub static EXTRA: &[&CardDef] = &[&tokens::ASTARTES_WARRIOR];
