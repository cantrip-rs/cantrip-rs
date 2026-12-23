use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 blue Kraken creature token with trample (CR 111.4).
pub static KRAKEN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Trample]),
    text: "Trample",
    ..token!(Kraken)
};

/// "Noncreature spells you cast have convoke." (CR 702.51a, 601.2h): any spell this creature's controller casts, from any zone,
/// that is no creature spell.
fn your_noncreature_spells_convoke(q: &dyn Query, source: ObjectId, caster: PlayerId, spell: ObjectId) -> PayWith {
    if q.controller(source) == caster && !q.chars(spell).is(CardType::Creature) {
        PayWith { convoke: true, ..PayWith::NONE }
    } else {
        PayWith::NONE
    }
}

pub static BACK: CardDef = CardDef {
    grants_pay_with: &[your_noncreature_spells_convoke],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::untap_targets,
        "At the beginning of your end step, untap up to four target creatures.",
    )
    .targets(&[targets::CREATURE.between(0, 4)])],
    ..oracle::CAETUS_SEA_TYRANT_OF_SEGOVIA
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| tokens::create(g, item.controller, &KRAKEN, 2).map(|_| ()),
        "When this Siege enters, create two 1/1 blue Kraken creature tokens with trample.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_SEGOVIA
};

pub static EXTRA: &[&CardDef] = &[&KRAKEN];
