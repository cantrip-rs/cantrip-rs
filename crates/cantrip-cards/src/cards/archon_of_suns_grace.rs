use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/2 white Pegasus creature token with flying (CR 111.3, 111.4).
pub static PEGASUS_2_2: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Pegasus)
};

/// "Constellation — Whenever an enchantment you control enters, create a 2/2 white Pegasus creature token with flying."
/// (CR 603.6a, 701.7a; constellation is an ability word, CR 207.2c).
fn create_a_pegasus(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PEGASUS_2_2, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Pegasus) }>,
        statics::have_lifelink,
        "Pegasus creatures you control have lifelink.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::enchantment_you_control_enters),
        create_a_pegasus,
        "Constellation — Whenever an enchantment you control enters, create a 2/2 white Pegasus creature token with flying.",
    )],
    ..oracle::ARCHON_OF_SUNS_GRACE
};

pub static EXTRA: &[&CardDef] = &[&PEGASUS_2_2];
