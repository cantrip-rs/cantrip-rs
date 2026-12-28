use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create X 1/1 white Human Soldier creature tokens, where X is the number of Humans you control." (CR 608.2h): counted once, as the
/// ability resolves; Human is a word of the text (CR 612.2).
fn a_soldier_for_each_human(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let human = g.words(item.object).subtype(Subtype::Human);
    let n = permanents_with_subtype_you_control(g, item.controller, human) as u32;
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, n)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_human_soldiers::<1>, "When Horn of Gondor enters, create a 1/1 white Human Soldier creature token."),
        ability(cost("{3}, {T}"), a_soldier_for_each_human, "{3}, {T}: Create X 1/1 white Human Soldier creature tokens, where X is the number of Humans you control."),
    ],
    ..oracle::HORN_OF_GONDOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
