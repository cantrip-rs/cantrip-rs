use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 blue Wizard creature token with "{1}, Sacrifice this token: Counter target noncreature spell unless its controller pays {1}."
/// (CR 111.4). The sacrifice is paid as a cost, so the token leaves before the counter is put on the stack.
pub static WIZARD_TOKEN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[ability(
        cost("{1}").and(SACRIFICE_THIS),
        effects::counter_first_target_unless_pays::<1>,
        "{1}, Sacrifice this token: Counter target noncreature spell unless its controller pays {1}.",
    )
    .targets(&[targets::NONCREATURE_SPELL])],
    text: "{1}, Sacrifice this token: Counter target noncreature spell unless its controller pays {1}.",
    ..token!(Wizard)
};

/// "When this creature enters, create a 1/1 blue Wizard creature token with ..." (CR 111.1): one token under the controller of the
/// resolving ability.
fn create_a_wizard_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WIZARD_TOKEN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_a_wizard_token,
        "When this creature enters, create a 1/1 blue Wizard creature token with \"{1}, Sacrifice this token: Counter target noncreature spell unless its controller pays {1}.\"",
    )],
    ..oracle::MAGES_ATTENDANT
};

/// The token definition the card table needs to find (as Adipose Offspring's Alien does).
pub static EXTRA: &[&CardDef] = &[&WIZARD_TOKEN];
