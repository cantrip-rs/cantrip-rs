use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 2/2 colorless Insect artifact creature token with flying named Wirefly (CR 111.4).
pub static WIREFLY: CardDef = CardDef {
    name: "Wirefly",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Insect]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..CardDef::BLANK
};

/// "{3}, {T}: Flip a coin. If you win the flip, create a 2/2 colorless Insect artifact creature token with flying named Wirefly.
/// If you lose the flip, destroy all permanents named Wirefly." (CR 705.1, 111.1). Permanents are named by their characteristics as
/// they are now (CR 201.2), so a Wirefly token is destroyed whichever source made it.
fn flip_for_wirefly(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won {
        tokens::create(g, item.controller, &WIREFLY, 1)?;
        return Ok(());
    }
    let named: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).name == "Wirefly").collect();
    g.destroy_all(&named);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}").and(TAP), flip_for_wirefly, "{3}, {T}: Flip a coin. If you win the flip, create a 2/2 colorless Insect artifact creature token with flying named Wirefly. If you lose the flip, destroy all permanents named Wirefly.")],
    ..oracle::WIREFLY_HIVE
};

pub static EXTRA: &[&CardDef] = &[&WIREFLY];
