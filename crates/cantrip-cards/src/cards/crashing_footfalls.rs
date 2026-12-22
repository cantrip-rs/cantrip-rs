use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

/// "Create two 4/4 green Rhino creature tokens with trample." Their color is a word of this spell's text (CR 612.2a, 612.4), so
/// they are made with the words of the spell: a text-changing effect on it can change the color they come out.
fn create_two_rhinos(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rhino = g.card_id(&RHINO);
    g.create_tokens_worded(&[(rhino, item.controller), (rhino, item.controller)], false, None, g.words(item.object))?;
    Ok(())
}

/// The 4/4 green Rhino creature token with trample that Crashing Footfalls makes.
static RHINO: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Trample]),
    ..token!(Rhino)
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_two_rhinos),
    abilities: &[suspend::ability(mana("{G}"), "Suspend 4\u{2014}{G}")],
    suspend: Some(SuspendDef { count: 4, cost: mana("{G}") }),
    ..oracle::CRASHING_FOOTFALLS
};

pub static EXTRA: &[&CardDef] = &[&RHINO];
