use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 3/3 green Tyranid Warrior creature token with trample (CR 111.1, 111.4). Tyranid Invasion makes it, one for each opponent.
pub static TYRANID_WARRIOR_3_3_TRAMPLE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Trample]),
    text: "Trample",
    ..token!(Tyranid Warrior)
};

/// "Create a number of 3/3 green Tyranid Warrior creature tokens with trample equal to the number of opponents you have." (CR 111.1):
/// the opponents of the spell's controller, counted as it resolves.
fn create_one_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &TYRANID_WARRIOR_3_3_TRAMPLE, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_one_for_each_opponent), ..oracle::TYRANID_INVASION };

pub static EXTRA: &[&CardDef] = &[&TYRANID_WARRIOR_3_3_TRAMPLE];
