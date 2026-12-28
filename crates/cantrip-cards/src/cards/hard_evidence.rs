use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// A 0/3 blue Crab creature token (CR 111.4, 205.3m). Hard Evidence is the only printed card that makes it.
static CRAB: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(3),
    ..token!(Crab)
};

/// "Create a 0/3 blue Crab creature token. Investigate." (CR 111.1, 701.16a): one Crab and one Clue, both under the spell's controller.
fn crab_and_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CRAB, 1)?;
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], crab_and_investigate),
    ..oracle::HARD_EVIDENCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE, &CRAB];
