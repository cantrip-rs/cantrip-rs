use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 colorless Robot Hero artifact creature token with flying" (CR 111.4): under the controller of the ability.
fn create_a_robot_hero(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ROBOT_HERO_FLYING, 1).map(|_| ())
}

/// "Draw a card" (CR 121.1): the controller of the ability draws one.
fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

/// A 1/1 colorless Robot Hero artifact creature token with flying (CR 111.4).
pub static ROBOT_HERO_FLYING: CardDef = CardDef {
    has_cost: false,
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..token!(Robot Hero)
};

static MODAL: ModalDef = modes(&[
    mode(create_a_robot_hero, "Create a 1/1 colorless Robot Hero artifact creature token with flying."),
    mode(draw_a_card, "Draw a card."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When Shuri enters, choose one \u{2014}\n\u{2022} Create a 1/1 colorless Robot Hero artifact creature token with flying.\n\u{2022} Draw a card.",
    )],
    ..oracle::SHURI_VIBRANIUM_TECHNOLOGIST
};

pub static EXTRA: &[&CardDef] = &[&ROBOT_HERO_FLYING];
