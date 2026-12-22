use cantrip_api::*;
use cantrip_mechanics::{surge, tokens};
use cantrip_oracle as oracle;

/// The 8/8 blue Octopus creature token (CR 111.4): 8/8 as defined, with no abilities.
pub static OCTOPUS: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(8),
    toughness: Some(8),
    ..token!(Octopus)
};
/// "Return all nonland permanents to their owners' hands" (CR 400.3, 400.7): every nonland permanent goes together, a
/// token ceasing to exist in a hand (CR 704.5d). Lands stay; the spell does not end the turn.
/// "If this spell's surge cost was paid, create an 8/8 blue Octopus creature token" (CR 702.117a), read as it resolves: the
/// token is made after the return, so it is not one of the permanents returned. A spell cast for its normal cost makes none.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonland: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    g.return_to_hand(&nonland);
    if surge::surged(g, item.object) {
        tokens::create(g, item.controller, &OCTOPUS, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[surge::way(mana("{3}{U}{U}"), "Surge {3}{U}{U}")],
    ..oracle::CRUSH_OF_TENTACLES
};

pub static EXTRA: &[&CardDef] = &[&OCTOPUS];
