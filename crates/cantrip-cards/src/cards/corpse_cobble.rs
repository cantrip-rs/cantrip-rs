use cantrip_api::*;
use cantrip_mechanics::{flashback, targets, tokens};
use cantrip_oracle as oracle;

/// The X/X blue and black Zombie creature token with menace (CR 111.3), its size given as it is made.
static ZOMBIE: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Black).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    keywords: Keywords::of(&[Keyword::Menace]),
    ..token!(Zombie)
};

/// "Create an X/X blue and black Zombie creature token with menace, where X is the total power of the sacrificed creatures": each as
/// it last existed on the battlefield (CR 608.2h), a negative power counting against the others. X sets the
/// token's power and toughness, so a negative total is kept, not raised to 0 (CR 107.1b's exception, 111.3; owner's ruling, #3716).
/// A 0/0 is still made, and dies at once (CR 704.5f).
fn corpse_cobble(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed: Vec<ObjectId> = g.history().spell_cost_objects(item.object, CostOrigin::PrintedAdditional, CostPart(0)).collect();
    let x = sacrificed.iter().map(|&id| g.chars(id).power.unwrap_or(0)).sum::<i32>();
    tokens::create_sized(g, item.object, item.controller, &ZOMBIE, (x, x), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, sacrifice any number of creatures": none is allowed, and the flashback pays it too
    // (CR 601.2b, 702.34a).
    additional_cost: Some(measured(&pay::chosen::SACRIFICE, targets::filters::creature)),
    spell: spell(&[], corpse_cobble),
    ways: &[flashback::way(cost("{3}{U}{B}"), "Flashback {3}{U}{B}")],
    ..oracle::CORPSE_COBBLE
};

pub static EXTRA: &[&CardDef] = &[&ZOMBIE];
