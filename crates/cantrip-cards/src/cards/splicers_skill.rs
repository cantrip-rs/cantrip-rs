use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 3/3 colorless Phyrexian Golem artifact creature token."
fn create_a_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &GOLEM, 1)?;
    Ok(())
}

static GOLEM: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Phyrexian Golem)
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_a_golem),
    splice: Some(Splice::onto_instant_or_sorcery(cost("{3}{W}"))),
    ..oracle::SPLICERS_SKILL
};

pub static EXTRA: &[&CardDef] = &[&GOLEM];
