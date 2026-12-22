use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{kicker, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 white Pegasus creature token with flying that this spell makes.
pub static PEGASUS: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..token!(Pegasus)
};

/// "Create a 1/1 white Pegasus creature token with flying." (CR 111.1, 701.7): one token under the spell's controller.
fn create_a_pegasus(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PEGASUS, 1)?;
    Ok(())
}

/// "Buyback—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast this spell. If you do, put
/// this card into your hand as it resolves.)" (CR 702.27a, 118.8): a non-mana buyback cost, paid with the other costs.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_a_pegasus),
    optional_cost: Some(kicker::non_mana(sacrifice(1, targets::filters::land))),
    labels: &["Cast without buyback", "Buyback\u{2014}Sacrifice a land"],
    replacements: &[BUYBACK],
    ..oracle::PEGASUS_STAMPEDE
};

pub static EXTRA: &[&CardDef] = &[&PEGASUS];
