use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

const RED_AND_WHITE: ColorSet = ColorSet::of(Color::Red).with(Color::White);

/// The three creature tokens (CR 111.4).
pub static WARRIOR: CardDef = CardDef {
    colors: Some(RED_AND_WHITE),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Trample, Keyword::Haste]),
    ..token!(Human Warrior)
};

pub static CLERIC: CardDef = CardDef {
    colors: Some(RED_AND_WHITE),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Lifelink, Keyword::Haste]),
    ..token!(Human Cleric)
};

const ROGUE_ENTERS: &str = "When this token enters, it deals 1 damage to any target.";

pub static ROGUE: CardDef = CardDef {
    colors: Some(RED_AND_WHITE),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Haste]),
    abilities: &[triggered(triggers::THIS_ENTERS, effects::damage_first_target::<1>, ROGUE_ENTERS).targets(&[targets::ANY])],
    text: "Haste\nWhen this token enters, it deals 1 damage to any target.",
    ..token!(Human Rogue)
};

fn a_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WARRIOR, 1)?;
    Ok(())
}

fn a_cleric(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CLERIC, 1)?;
    Ok(())
}

fn a_rogue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ROGUE, 1)?;
    Ok(())
}

/// "Choose one at random." (CR 700.2, 603.3c): the mode is chosen as the ability goes on the stack.
static MODAL: ModalDef = modes(&[
    mode(a_warrior, "3/1 Human Warrior with trample and haste."),
    mode(a_cleric, "2/1 Human Cleric with lifelink and haste."),
    mode(a_rogue, "1/2 Human Rogue with haste and \"When this token enters, it deals 1 damage to any target.\""),
])
.chosen_at_random();

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::YOUR_UPKEEP,
        &MODAL,
        "At the beginning of your upkeep, choose one at random. Create a red and white creature token with those characteristics.\n\u{2022} 3/1 Human Warrior with trample and haste.\n\u{2022} 2/1 Human Cleric with lifelink and haste.\n\u{2022} 1/2 Human Rogue with haste and \"When this token enters, it deals 1 damage to any target.\"",
    )],
    ..oracle::OUTLAWS_MERRIMENT
};

pub static EXTRA: &[&CardDef] = &[&WARRIOR, &CLERIC, &ROGUE];
