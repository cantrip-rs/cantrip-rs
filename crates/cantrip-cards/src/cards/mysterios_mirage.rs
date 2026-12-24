use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

/// The intervening "if you discarded a card this turn" (CR 603.4): checked as the end step begins and again on resolution.
fn discarded_a_card_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    history::cards_discarded_this_turn(q, asker.controller) > 0
}

/// "Create a 3/3 blue Illusion Villain creature token" (CR 111.1): one, under the controller of the ability.
fn create_an_illusion_villain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ILLUSION_VILLAIN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_an_illusion_villain,
        "At the beginning of your end step, if you discarded a card this turn, create a 3/3 blue Illusion Villain creature token.",
    )
    .condition(discarded_a_card_this_turn)],
    ..oracle::MYSTERIOS_MIRAGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ILLUSION_VILLAIN];
