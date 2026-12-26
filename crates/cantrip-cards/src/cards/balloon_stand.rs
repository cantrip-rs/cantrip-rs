use cantrip_api::*;
use cantrip_mechanics::{attractions, effects, select, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 red Balloon creature token with flying (CR 111.4).
pub static BALLOON: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Balloon)
};

const A_BALLOON: select::Selection = select::Selection::of(select::exactly(1), &[select::subtype_card(Subtype::Balloon)]).called("Balloon");

/// "Create a 1/1 red Balloon creature token with flying." (CR 111.1)
fn create_a_balloon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BALLOON, 1)?;
    Ok(())
}

/// "Sacrifice a Balloon. If you do, target creature gains flying until end of turn." (CR 701.21a, 608.2c): not optional, so a
/// controller with a Balloon sacrifices one, their choice of several, and with none the target gains nothing.
fn sacrifice_a_balloon_for_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, A_BALLOON)?.is_empty() {
        effects::first_target_gains_flying(g, item)?;
    }
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(create_a_balloon, "Create a 1/1 red Balloon creature token with flying."),
    mode(sacrifice_a_balloon_for_flying, "Sacrifice a Balloon. If you do, target creature gains flying until end of turn.")
        .targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        attractions::THIS_IS_VISITED,
        &MODAL,
        "Visit — Choose one. • Create a 1/1 red Balloon creature token with flying. • Sacrifice a Balloon. If you do, target creature gains flying until end of turn.",
    )],
    ..oracle::BALLOON_STAND
};

pub static EXTRA: &[&CardDef] = &[&BALLOON];
