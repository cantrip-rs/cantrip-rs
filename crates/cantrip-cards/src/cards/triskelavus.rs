use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 colorless Triskelavite artifact creature token with flying and "Sacrifice this token: This token deals 1 damage to any
/// target." (CR 111.10). Its damage comes from the token itself (CR 113.3).
pub static TRISKELAVITE: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::damage_first_target::<1>,
        "Sacrifice this token: This token deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    text: "Flying\nSacrifice this token: This token deals 1 damage to any target.",
    ..token!(Triskelavite)
};

/// "{1}, Remove a +1/+1 counter from this creature: Create a 1/1 colorless Triskelavite token ..." (CR 602.2, 111.10): the {1} and
/// the counter are both paid as the cost, and the token is created on resolution.
fn create_a_triskelavite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &TRISKELAVITE, 1)?;
    Ok(())
}

/// The token the ability makes, registered with the card so the table holds it (`tokens::create` needs that).
pub static EXTRA: &[&CardDef] = &[&TRISKELAVITE];

pub static CARD: CardDef = CardDef {
    // "This creature enters with three +1/+1 counters on it" (CR 614.1c).
    enters: Some(effects::enters_with_plus_one_counters::<3>),
    abilities: &[ability(
        cost("{1}").and(remove_counters(CounterKind::PlusOne, 1)),
        create_a_triskelavite,
        "{1}, Remove a +1/+1 counter from this creature: Create a 1/1 colorless Triskelavite artifact creature token with flying. It has \"Sacrifice this token: This token deals 1 damage to any target.\"",
    )],
    ..oracle::TRISKELAVUS
};
