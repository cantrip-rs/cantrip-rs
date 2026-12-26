use cantrip_api::*;
use cantrip_mechanics::{flashback, players::opponents_with_three_or_more_poison_counters, tokens};
use cantrip_oracle as oracle;

/// The X/X green Phyrexian Wurm creature token with trample and toxic 1 (CR 111.4, 702.164a), its size given as it is made.
pub static PHYREXIAN_WURM: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    keywords: Keywords::of(&[Keyword::Trample]),
    toxic: 1,
    text: "Trample\nToxic 1 (Players dealt combat damage by this creature also get a poison counter.)",
    ..token!(Phyrexian Wurm)
};

/// "Create an X/X green Phyrexian Wurm creature token with trample and toxic 1, where X is the amount of mana spent to cast this spell. Then
/// for each opponent with three or more poison counters, you create another one of those tokens" (CR 601.2h, 608.2c): X is the mana spent
/// whichever way it was cast, 0 for a copy (CR 707.10), and "another one" is of the same size.
fn create_wurms(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = g.obj(item.object).spent.total() as i32;
    tokens::create_sized(g, item.object, you, &PHYREXIAN_WURM, (x, x), 1)?;
    let more = opponents_with_three_or_more_poison_counters(g, you).len() as u32;
    tokens::create_sized(g, item.object, you, &PHYREXIAN_WURM, (x, x), more)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_wurms),
    ways: &[flashback::way(cost("{8}{G}{G}"), "Flashback {8}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::WURMQUAKE
};

pub static EXTRA: &[&CardDef] = &[&PHYREXIAN_WURM];
