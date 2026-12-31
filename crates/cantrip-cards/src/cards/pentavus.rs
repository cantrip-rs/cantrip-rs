use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// The 1/1 colorless Pentavite artifact creature token with flying (CR 111.4). Pentavus makes it; the card file lists it in its
/// `EXTRA`.
pub static PENTAVITE: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..token!(Pentavite)
};

/// "Create a 1/1 colorless Pentavite artifact creature token with flying" (CR 111.1): one under the ability's controller.
fn create_a_pentavite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PENTAVITE, 1)?;
    Ok(())
}

/// "Sacrifice a Pentavite" (CR 701.21a, 205.3m): a Pentavite its controller controls, which the cost sees to. The type is a word of
/// this card's text (CR 612.2).
fn pentavite(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Pentavite))
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<5>),
    abilities: &[
        ability(
            cost("{1}").and(remove_counters(CounterKind::PlusOne, 1)),
            create_a_pentavite,
            "{1}, Remove a +1/+1 counter from this creature: Create a 1/1 colorless Pentavite artifact creature token with flying.",
        ),
        ability(
            cost("{1}").and(sacrifice(1, pentavite)),
            effects::plus_one_counter_on_this,
            "{1}, Sacrifice a Pentavite: Put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::PENTAVUS
};

pub static EXTRA: &[&CardDef] = &[&PENTAVITE];
