use cantrip_api::*;
use cantrip_mechanics::{choose, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// The tokens to choose from, in the order of `labels`.
const CHOICES: [&CardDef; 3] = [&tokens::CLUE, &tokens::FOOD, &tokens::TREASURE];

/// "Create your choice of a Clue token, a Food token, or a Treasure token" (CR 608.2d, 111.10): chosen as the ability resolves.
fn create_your_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let labels = (0..CHOICES.len() as u8).map(|option| Label::Card(card, option)).collect();
    let chosen = choose::one_of(g, item.controller, item.object, labels)?;
    tokens::create_by_rule(g, item.controller, CHOICES[usize::from(chosen)], 1, false)?;
    Ok(())
}

/// "Gets +1/+1 for each noncreature token you control" (CR 613.4c, layer 7c): "you" is its controller, and the tokens are judged as
/// the layers make them, so a Treasure that has become a creature doesn't count.
fn plus_one_per_noncreature_token_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let you = state.obj(source).controller;
    let n = state
        .battlefield()
        .iter()
        .filter(|&&id| state.obj(id).controller == you && state.obj(id).token && !view.chars(id).is(CardType::Creature))
        .count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_one_per_noncreature_token_you_control,
        "The Third Doctor gets +1/+1 for each noncreature token you control.",
    )],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_your_choice,
        "When The Third Doctor enters, create your choice of a Clue token, a Food token, or a Treasure token.",
    )],
    labels: &["Clue", "Food", "Treasure"],
    ..oracle::THE_THIRD_DOCTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE, &tokens::FOOD, &tokens::TREASURE];
