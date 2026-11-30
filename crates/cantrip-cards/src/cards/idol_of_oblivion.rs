use cantrip_api::*;
use cantrip_mechanics::{effects, history, tokens};
use cantrip_oracle as oracle;

/// "Activate only if you created a token this turn." (CR 602.1b, 602.5): asked as the ability is activated, of the history - a token
/// created before this artifact entered, or one that has since left the battlefield, still counts (the card's ruling).
fn you_created_a_token_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    history::created_a_token_this_turn(q, asker.controller)
}

/// "Create a 10/10 colorless Eldrazi creature token." (CR 111.1)
fn eldrazi(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELDRAZI_10_10, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, |g, item| effects::draw(g, item, 1), "{T}: Draw a card. Activate only if you created a token this turn.")
            .condition(you_created_a_token_this_turn),
        ability(
            cost("{8}").and(TAP).and(SACRIFICE_THIS),
            eldrazi,
            "{8}, {T}, Sacrifice this artifact: Create a 10/10 colorless Eldrazi creature token.",
        ),
    ],
    ..oracle::IDOL_OF_OBLIVION
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_10_10];
