use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::YOU_DRAW_YOUR_SECOND_CARD;
use cantrip_oracle as oracle;

/// "You may pay {0} rather than pay the cycling cost of the first card you cycle each turn" (CR 118.9, 702.29a): a cycling ability
/// its controller activates, if they have cycled no card yet this turn, on anyone's turn and whether or not Gavi was there for it.
fn free_first_cycle(q: &dyn Query, asker: &Asker, activator: PlayerId, _: ObjectId, def: &ActivatedDef) -> Option<ManaCost> {
    let first = || !q.history().this_turn().iter().any(|r| matches!(r.event, Event::Cycled { player, .. } if player == activator));
    (def.cycling && activator == asker.controller && first()).then_some(ManaCost::ZERO)
}

/// "Create a 2/2 red and white Dinosaur Cat creature token" (CR 111.1).
fn create_a_dinosaur_cat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DINOSAUR_CAT, 1)?;
    Ok(())
}

static DINOSAUR_CAT: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Creature]),
    colors: Some(ColorSet(ColorSet::of(Color::Red).0 | ColorSet::of(Color::White).0)),
    power: Some(2),
    toughness: Some(2),
    ..token!(Dinosaur Cat)
};

pub static CARD: CardDef = CardDef {
    ability_alternatives: &[free_first_cycle],
    abilities: &[triggered(
        YOU_DRAW_YOUR_SECOND_CARD,
        create_a_dinosaur_cat,
        "Whenever you draw your second card each turn, create a 2/2 red and white Dinosaur Cat creature token.",
    )],
    ..oracle::GAVI_NEST_WARDEN
};

pub static EXTRA: &[&CardDef] = &[&DINOSAUR_CAT];
