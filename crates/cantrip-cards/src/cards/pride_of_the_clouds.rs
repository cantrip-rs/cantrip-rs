use cantrip_api::*;
use cantrip_mechanics::{forecast, statics, tokens};
use cantrip_oracle as oracle;

/// The 1/1 white and blue Bird creature token with flying (CR 111.4).
pub static WHITE_BLUE_BIRD: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::White).0 | ColorSet::of(Color::Blue).0)),
    ..tokens::BIRD
};

/// "+1/+1 for each other creature on the battlefield with flying" (CR 613.4c): the creatures as the earlier layers made them,
/// whoever controls them, a creature that lost or gained flying (layer 6) counted as it now is.
fn plus_one_per_other_flying_creature(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let flies = |id: ObjectId| {
        let c = view.chars(id);
        c.is(CardType::Creature) && c.has(Keyword::Flying)
    };
    let n = view.state().battlefield().iter().filter(|&&id| id != source && flies(id)).count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

fn create_a_white_blue_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WHITE_BLUE_BIRD, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_one_per_other_flying_creature,
        "This creature gets +1/+1 for each other creature on the battlefield with flying.",
    )],
    abilities: &[forecast::ability(
        "Forecast \u{2014} {2}{W}{U}, Reveal this creature from your hand: Create a 1/1 white and blue Bird creature token with flying. (Activate only during your upkeep and only once each turn.)",
        cost("{2}{W}{U}"),
        &[],
        create_a_white_blue_bird,
    )],
    ..oracle::PRIDE_OF_THE_CLOUDS
};

pub static EXTRA: &[&CardDef] = &[&WHITE_BLUE_BIRD];
