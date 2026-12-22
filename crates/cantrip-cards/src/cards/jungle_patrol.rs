use cantrip_api::*;
use cantrip_mechanics::{library, tokens};
use cantrip_oracle as oracle;

/// The 0/1 green Wall creature token with defender named Wood (CR 111.4).
static WOOD: CardDef = CardDef {
    name: "Wood",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Wall]),
    power: Some(0),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Defender]),
    text: "Defender",
    ..CardDef::BLANK
};

pub static EXTRA: &[&CardDef] = &[&WOOD];

fn create_wood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WOOD, 1)?;
    Ok(())
}

/// "A token named Wood": any token with that name, whatever made it (CR 201.2a).
fn token_named_wood(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.obj(id).token && library::object_names(q, id).contains(&"Wood")
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{G}, {T}"), create_wood, "{1}{G}, {T}: Create a 0/1 green Wall creature token with defender named Wood."),
        mana_ability(sacrifice(1, token_named_wood), add_n(Mana::R, 1), "Sacrifice a token named Wood: Add {R}."),
    ],
    ..oracle::JUNGLE_PATROL
};
