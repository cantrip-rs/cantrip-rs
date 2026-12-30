use cantrip_api::*;
use cantrip_mechanics::statics::{self, plus_pt};
use cantrip_mechanics::{lands, targets, triggers};
use cantrip_oracle as oracle;

/// "That creature is black and is a Nightmare in addition to its other creature types." (CR 105.3, 611.2e, 614.12): black
/// alone (the official ruling), a Nightmare beside its other types, as it enters and for as long as it stays that object.
static AS_A_BLACK_NIGHTMARE: EntersAs =
    EntersAs { subtypes: &[Subtype::Nightmare], colors: Some(ColorSet::of(Color::Black)), ..EntersAs::NONE };

/// "Put target creature card from a graveyard onto the battlefield under your control." (CR 110.2a, 608.2b)
fn reanimate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield_as(card, item.controller, item, &AS_A_BLACK_NIGHTMARE)?;
    Ok(())
}

/// "When Chainer leaves the battlefield, exile all Nightmares." (CR 603.6c, 701.13a): every player's, at once.
fn exile_all_nightmares(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nightmare = g.words(item.object).subtype(Subtype::Nightmare);
    let all: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).has_subtype(nightmare)).collect();
    g.exile_all(&all);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::all_of_subtype::<{ lands::sub(Subtype::Nightmare) }>,
        plus_pt::<1, 1>,
        "All Nightmares get +1/+1.",
    )],
    abilities: &[
        ability(
            cost("{B}{B}{B}").and(life(3)),
            reanimate,
            "{B}{B}{B}, Pay 3 life: Put target creature card from a graveyard onto the battlefield under your control. That creature is black and is a Nightmare in addition to its other creature types.",
        )
        .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD]),
        triggered(triggers::THIS_LEAVES, exile_all_nightmares, "When Chainer leaves the battlefield, exile all Nightmares."),
    ],
    ..oracle::CHAINER_DEMENTIA_MASTER
};
