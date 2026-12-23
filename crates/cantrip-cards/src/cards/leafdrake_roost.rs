use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, tokens};
use cantrip_oracle as oracle;

/// "{G}{U}, {T}: Create a 2/2 green and blue Drake creature token with flying." (CR 111.1, 608.2).
fn create_a_drake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DRAKE, 1)?;
    Ok(())
}

/// The 2/2 green and blue Drake creature token with flying that Leafdrake Roost makes.
static DRAKE: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Green).0 | ColorSet::of(Color::Blue).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..token!(Drake)
};

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{G}{U}, {T}: Create a 2/2 green and blue Drake creature token with flying.\"",
    )],
    delayed: &[ability(
        cost("{G}{U}").and(TAP),
        create_a_drake,
        "{G}{U}, {T}: Create a 2/2 green and blue Drake creature token with flying.",
    )],
    enchant: Some(targets::LAND),
    ..oracle::LEAFDRAKE_ROOST
};

/// The Drake token definition, so the engine's card table holds it (`CardTable::id_of`).
pub static EXTRA: &[&CardDef] = &[&DRAKE];
