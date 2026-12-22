use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 1/1 colorless Eldrazi Scion token (CR 111.4): "Sacrifice this token: Add {C}." (CR 605.1a).
pub static SCION: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[mana_ability(SACRIFICE_THIS, add(Mana::C), "Sacrifice this token: Add {C}.")],
    text: "Sacrifice this token: Add {C}.",
    ..token!(Eldrazi Scion)
};

/// "Create three 1/1 colorless Eldrazi Scion creature tokens" (CR 111.1, 111.2).
fn create_three_scions(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SCION, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{6}").and(TAP).and(SACRIFICE_THIS),
            create_three_scions,
            "{6}, {T}, Sacrifice this land: Create three 1/1 colorless Eldrazi Scion creature tokens. They have \"Sacrifice this token: Add {C}.\"",
        ),
    ],
    ..oracle::SPAWNING_BED
};

pub static EXTRA: &[&CardDef] = &[&SCION];
