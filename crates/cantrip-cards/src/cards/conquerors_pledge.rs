use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 1/1 white Kor Soldier creature token (CR 111.1) that Conqueror's Pledge makes.
pub static KOR_SOLDIER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Kor Soldier)
};

/// "Create six 1/1 white Kor Soldier creature tokens. If this spell was kicked, create twelve of those tokens instead." (CR 111.1,
/// 111.2, 702.33d): twelve if the spell was kicked (`item.kicked`), six if not.
fn create_six_or_twelve_kor_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = if item.kicked > 0 { 12 } else { 6 };
    tokens::create(g, item.controller, &KOR_SOLDIER, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{6}")),
    spell: spell(&[], create_six_or_twelve_kor_soldiers),
    ..oracle::CONQUERORS_PLEDGE
};

pub static EXTRA: &[&CardDef] = &[&KOR_SOLDIER];
