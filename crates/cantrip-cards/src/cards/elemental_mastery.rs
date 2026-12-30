use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, delayed, statics::has_delayed_ability, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 red Elemental creature token with haste (CR 111.1, 111.4): the Elemental token as it is, with haste added to its text.
pub static ELEMENTAL_1_1_RED_HASTE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Haste]),
    text: "Haste",
    ..token!(Elemental)
};

/// "{T}: Create X 1/1 red Elemental creature tokens with haste, where X is this creature's power. Exile them at the beginning of the
/// next end step." (CR 107.1b, 608.2h, 603.7c): the enchanted creature's power as it last was on the battlefield, the ability being the
/// creature's so its controller gets the tokens (CR 113.8). Delayed ability 1 is the exile, about exactly the tokens made; none
/// is made for a power of 0 or less, so none is exiled.
fn make_elementals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = targets::power_or_last_known(g, item.object);
    if power <= 0 {
        return Ok(());
    }
    let created = tokens::create(g, item.controller, &ELEMENTAL_1_1_RED_HASTE, power as u32)?;
    delayed::at_next_end_step_about(g, item, 1, &created);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[
        ability(TAP, make_elementals, "{T}: Create X 1/1 red Elemental creature tokens with haste, where X is this creature's power. Exile them at the beginning of the next end step."),
        delayed_trigger(delayed::exile_subject, "Exile them at the beginning of the next end step."),
    ],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        has_delayed_ability::<0>,
        "Enchanted creature has \"{T}: Create X 1/1 red Elemental creature tokens with haste, where X is this creature's power. Exile them at the beginning of the next end step.\"",
    )],
    ..oracle::ELEMENTAL_MASTERY
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL_1_1_RED_HASTE];
