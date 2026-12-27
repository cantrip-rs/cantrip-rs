use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may, morph, tokens, triggers::THIS_DEALT_DAMAGE};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CreateInsects", "create that many 1/1 green Insect creature tokens?", "Chosen as Broodhatch Nantuko's ability resolves", "Create", "Don't");

/// "Whenever this creature is dealt damage, you may create that many 1/1 green Insect creature tokens" (CR 120.2, 603.2c, 111.1):
/// the damage dealt, lethal or not, is the count (`damage_amount`), all made together. Morph {2}{G} (CR 702.37a).
fn create_that_many_insects(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if ask_may(g, you, item.object, Purpose::Ask(&ASK))? {
        tokens::create(g, you, &tokens::INSECT, item.matched_damage_amount())?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{G}")), "Morph {2}{G}")],
    abilities: &[triggered(
        THIS_DEALT_DAMAGE,
        create_that_many_insects,
        "Whenever this creature is dealt damage, you may create that many 1/1 green Insect creature tokens.",
    )
    .damage_amount()],
    ..oracle::BROODHATCH_NANTUKO
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT];
