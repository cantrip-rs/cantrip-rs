use cantrip_api::*;
use cantrip_mechanics::{statics, tokens};
use cantrip_oracle as oracle;

/// The 1/1 white Cat Bird creature token with flying (CR 111.4).
static CAT_BIRD: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..token!(Cat Bird)
};

/// "This creature gets +1/+1 for each other creature you control with flying" (CR 613.4c, layer 7c): the creatures as the earlier
/// layers made them, a creature that gained or lost flying (layer 6) counted as it is now.
fn plus_one_per_other_flying_creature_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let you = state.obj(source).controller;
    let n = state
        .battlefield()
        .iter()
        .filter(|&&id| {
            let c = view.chars(id);
            id != source && state.obj(id).controller == you && c.is(CardType::Creature) && c.has(Keyword::Flying)
        })
        .count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

fn create_a_cat_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CAT_BIRD, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_one_per_other_flying_creature_you_control,
        "This creature gets +1/+1 for each other creature you control with flying.",
    )],
    abilities: &[ability(cost("{2}{W}{U}"), create_a_cat_bird, "{2}{W}{U}: Create a 1/1 white Cat Bird creature token with flying.")],
    ..oracle::SKYCAT_SOVEREIGN
};

pub static EXTRA: &[&CardDef] = &[&CAT_BIRD];
