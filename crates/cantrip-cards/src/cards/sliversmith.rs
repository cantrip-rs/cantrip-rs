use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 1/1 colorless Sliver artifact creature token named Metallic Sliver (CR 111.4). The text names it, so a text change of
/// "Sliver" changes its subtype and not its name (CR 612.2): it is not written with `token!`.
pub static METALLIC_SLIVER: CardDef = CardDef {
    name: "Metallic Sliver",
    has_cost: false,
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Sliver]),
    power: Some(1),
    toughness: Some(1),
    ..CardDef::BLANK
};

/// "Create a 1/1 colorless Sliver artifact creature token named Metallic Sliver" (CR 111.1).
fn create_a_metallic_sliver(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &METALLIC_SLIVER, 1)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&METALLIC_SLIVER];

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP).and(discard_cards(1)),
        create_a_metallic_sliver,
        "{1}, {T}, Discard a card: Create a 1/1 colorless Sliver artifact creature token named Metallic Sliver.",
    )],
    ..oracle::SLIVERSMITH
};
