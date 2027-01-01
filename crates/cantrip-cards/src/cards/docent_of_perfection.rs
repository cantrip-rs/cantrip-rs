use cantrip_api::*;
use cantrip_mechanics::{lands::sub, permanents_with_subtype_you_control, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 blue Human Wizard creature token (CR 111.4).
pub static HUMAN_WIZARD: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Human Wizard)
};

fn create_a_human_wizard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HUMAN_WIZARD, 1)?;
    Ok(())
}

/// "Create a 1/1 blue Human Wizard creature token. Then if you control three or more Wizards, transform this creature." (CR
/// 608.2c, 701.27a): permanents with the Wizard type, the word read through this card's text (CR 612.2), counted as it resolves.
fn create_then_transform_with_three_wizards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    create_a_human_wizard(g, item)?;
    g.end_sentence();
    let wizard = g.words(item.object).subtype(Subtype::Wizard);
    if permanents_with_subtype_you_control(g, item.controller, wizard) >= 3 {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

const ANTHEM: &str = "Wizards you control get +2/+1 and have flying.";

/// "Final Iteration": flying is a core keyword; the anthem is one effect in two layers (CR 613.6).
pub static BACK: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::your_of_subtype::<{ sub(Subtype::Wizard) }>, statics::have_flying, ANTHEM),
        static_ability(Layer::PtModify, statics::your_of_subtype::<{ sub(Subtype::Wizard) }>, statics::plus_pt::<2, 1>, ANTHEM).continues(),
    ],
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        create_a_human_wizard,
        "Whenever you cast an instant or sorcery spell, create a 1/1 blue Human Wizard creature token.",
    )],
    ..oracle::FINAL_ITERATION
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        create_then_transform_with_three_wizards,
        "Whenever you cast an instant or sorcery spell, create a 1/1 blue Human Wizard creature token. Then if you control three or more Wizards, transform this creature.",
    )],
    back: Some(&BACK),
    ..oracle::DOCENT_OF_PERFECTION
};

pub static EXTRA: &[&CardDef] = &[&HUMAN_WIZARD];
