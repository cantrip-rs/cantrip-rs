use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

const ASK: Question =
    Question::new("AddTwoColorlessNotForSpells", "add {C}{C}?", "This mana can't be spent to cast spells", "Add {C}{C}", "Don't add");

/// "You may add {C}{C}. This mana can't be spent to cast spells." (CR 603.5, 106.6): the "may" is asked as the trigger resolves.
fn may_add_two_colorless(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.add_restricted_mana(item.controller, Mana::C, 2, ManaRestriction::NotSpells);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        may_add_two_colorless,
        "At the beginning of your upkeep, you may add {C}{C}. This mana can't be spent to cast spells.",
    )
    .produces_mana()],
    ..oracle::THRAN_TURBINE
};
