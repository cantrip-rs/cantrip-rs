use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, tokens};
use cantrip_oracle as oracle;

/// "{T}: Create a 5/5 green Beast creature token with trample." (CR 111.1, 608.2).
fn create_a_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BEAST, 1)?;
    Ok(())
}

/// The 5/5 green Beast creature token with trample that Spawning Grounds makes.
static BEAST: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(5),
    toughness: Some(5),
    keywords: Keywords::of(&[Keyword::Trample]),
    ..token!(Beast)
};

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: Create a 5/5 green Beast creature token with trample.\"",
    )],
    delayed: &[ability(TAP, create_a_beast, "{T}: Create a 5/5 green Beast creature token with trample.")],
    enchant: Some(targets::LAND),
    ..oracle::SPAWNING_GROUNDS
};

/// The Beast token definition, so the engine's card table holds it (`CardTable::id_of`).
pub static EXTRA: &[&CardDef] = &[&BEAST];
