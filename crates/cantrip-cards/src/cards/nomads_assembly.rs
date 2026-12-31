use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Kor Soldier creature token for each creature you control." (CR 111.1, 608.2h): the creatures you control
/// are counted as the spell resolves, and the tokens are made together under its controller. Zero creatures makes none.
fn a_kor_soldier_for_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = creatures_you_control(g, item.controller) as u32;
    tokens::create(g, item.controller, &KOR_SOLDIER, count)?;
    Ok(())
}

static KOR_SOLDIER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Kor Soldier)
};

/// Rebound (CR 702.88a) is the card's flag: cast from hand and resolved, it is exiled instead, and it may be cast from exile at
/// the beginning of its controller's next upkeep.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], a_kor_soldier_for_each_creature),
    rebound: true,
    ..oracle::NOMADS_ASSEMBLY
};

pub static EXTRA: &[&CardDef] = &[&KOR_SOLDIER];
