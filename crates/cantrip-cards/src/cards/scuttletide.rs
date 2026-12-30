use cantrip_api::*;
use cantrip_mechanics::{statics, tokens};
use cantrip_oracle as oracle;

/// The 0/3 blue Crab creature token (CR 111.4). Hard Evidence makes the same one.
static CRAB: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(3),
    ..token!(Crab)
};

/// "Create a 0/3 blue Crab creature token" (CR 111.1): one Crab under the activating player's control.
fn create_a_crab(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CRAB, 1)?;
    Ok(())
}

/// "Crabs you control" while delirium holds (CR 207.2c, 613.4c, layer 7c): creatures under the source's controller's control with the Crab
/// type as the earlier layers made them, the type read through the source's text (CR 612).
fn crabs_you_control_with_delirium(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    let words = view.words(source);
    view.state().obj(affected).controller == view.state().obj(source).controller
        && chars.is(CardType::Creature)
        && chars.has_subtype(words.subtype(Subtype::Crab))
        && statics::delirium(view, source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(discard_cards(1)), create_a_crab, "{1}, Discard a card: Create a 0/3 blue Crab creature token.")],
    statics: &[static_ability(
        Layer::PtModify,
        crabs_you_control_with_delirium,
        statics::plus_pt::<1, 1>,
        "Delirium \u{2014} Crabs you control get +1/+1 as long as there are four or more card types among cards in your graveyard.",
    )],
    ..oracle::SCUTTLETIDE
};

/// The 0/3 Crab token the ability makes.
pub static EXTRA: &[&CardDef] = &[&CRAB];
