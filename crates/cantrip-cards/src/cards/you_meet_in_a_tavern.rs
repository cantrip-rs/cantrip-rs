use cantrip_api::*;
use cantrip_mechanics::{effects, library, select};
use cantrip_oracle as oracle;

/// "Form a Party" (CR 701.20a, 701.20e): the five are looked at, the creature cards taken are revealed.
fn form_a_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::creature_cards(select::ANY_NUMBER);
    library::look_at_top_select(g, item.controller, item.object, 5, rule, true, library::Rest::BottomRandom)?;
    Ok(())
}

/// "Choose one" (CR 700.2). "Start a Brawl" affects the creatures you control as it resolves (CR 611.2c).
static MODAL: ModalDef = modes(&[
    mode(
        form_a_party,
        "Form a Party \u{2014} Look at the top five cards of your library. You may reveal any number of creature cards from among them and put them into your hand. Put the rest on the bottom of your library in a random order.",
    ),
    mode(effects::creatures_you_control_get::<2, 2>, "Start a Brawl \u{2014} Creatures you control get +2/+2 until end of turn."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::YOU_MEET_IN_A_TAVERN };
